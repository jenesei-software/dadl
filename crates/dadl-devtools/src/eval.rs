use crate::ToolError;
use dadl_analyzer::entity_type_environment;
use dadl_expressions::{Decimal, EvaluationContext, ExprValue, ExpressionEngine, ValueType};
use dadl_model::{ApplicationModel, EntityModel, FieldModel, FieldType};
use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

/// Result of compiling and evaluating a debug expression.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EvalReport {
    pub entity: String,
    pub expression: String,
    #[serde(rename = "type")]
    pub result_type: String,
    pub references: Vec<String>,
    pub value: Value,
}

pub(crate) struct PreparedEvaluation {
    pub context: EvaluationContext,
    pub provided_computed: BTreeMap<String, ExprValue>,
    pub compiled_computed: BTreeMap<String, dadl_expressions::CompiledExpression>,
}

pub(crate) fn prepare_entity_evaluation(
    model: &ApplicationModel,
    entity_name: &str,
    environment: &dadl_expressions::TypeEnvironment,
    context_json: &Value,
) -> Result<PreparedEvaluation, ToolError> {
    let entity = model.entities.get(entity_name).ok_or_else(|| {
        ToolError::new(
            "DADL_UNKNOWN_ENTITY",
            format!("unknown entity `{entity_name}`"),
        )
    })?;
    let context_object = context_json.as_object().ok_or_else(|| {
        ToolError::new(
            "DADL_INVALID_CONTEXT",
            "context must be a JSON object keyed by field names",
        )
    })?;
    for key in context_object.keys() {
        if !entity.fields.contains_key(key) {
            return Err(ToolError::new(
                "DADL_INVALID_CONTEXT",
                format!("unknown context field `{key}` for entity `{entity_name}`"),
            ));
        }
    }
    let mut context = EvaluationContext::new();
    let mut provided_computed = BTreeMap::new();
    for (field_name, field_model) in &entity.fields {
        if field_model.is_computed() {
            if let Some(raw) = context_object.get(field_name) {
                let value = convert_field_value(
                    model,
                    field_model,
                    raw,
                    &format!("{entity_name}.{field_name}"),
                    0,
                    &mut BTreeSet::new(),
                )?;
                context.insert(field_name.clone(), value.clone());
                provided_computed.insert(field_name.clone(), value);
            }
            continue;
        }
        let raw = context_object
            .get(field_name)
            .cloned()
            .unwrap_or(Value::Null);
        let value = convert_field_value(
            model,
            field_model,
            &raw,
            &format!("{entity_name}.{field_name}"),
            0,
            &mut BTreeSet::new(),
        )?;
        context.insert(field_name.clone(), value);
    }
    let mut compiled_computed = BTreeMap::new();
    for (field_name, field_model) in &entity.fields {
        if let Some(expression) = &field_model.computed {
            let compiled = ExpressionEngine::compile(expression, environment).map_err(|error| {
                ToolError::new(
                    "DADL_INVALID_EXPRESSION",
                    format!("computed field `{entity_name}.{field_name}`: {error}"),
                )
            })?;
            compiled_computed.insert(field_name.clone(), compiled);
        }
    }
    Ok(PreparedEvaluation {
        context,
        provided_computed,
        compiled_computed,
    })
}

/// Compile and evaluate an expression against an entity type environment and JSON
/// context object.
pub fn evaluate_expression(
    model: &ApplicationModel,
    entity_name: &str,
    expression: &str,
    context_json: &Value,
) -> Result<EvalReport, ToolError> {
    let environment = entity_type_environment(model, entity_name).ok_or_else(|| {
        ToolError::new(
            "DADL_UNKNOWN_ENTITY",
            format!("unknown entity `{entity_name}`"),
        )
    })?;
    let compiled = ExpressionEngine::compile(expression, &environment).map_err(|error| {
        ToolError::new(
            "DADL_INVALID_EXPRESSION",
            format!("expression `{expression}`: {error}"),
        )
    })?;
    let prepared = prepare_entity_evaluation(model, entity_name, &environment, context_json)?;
    let mut context = prepared.context;
    let mut computed_cache = prepared.provided_computed;
    for reference in compiled.references() {
        if prepared.compiled_computed.contains_key(reference)
            && !computed_cache.contains_key(reference)
        {
            compute_computed_field(
                reference,
                &prepared.compiled_computed,
                &mut context,
                &mut computed_cache,
            )?;
        }
    }
    let evaluated = compiled.evaluate(&context).map_err(|error| {
        ToolError::new(
            "DADL_EVAL_ERROR",
            format!("expression `{expression}` failed: {error}"),
        )
    })?;
    Ok(EvalReport {
        entity: entity_name.to_string(),
        expression: expression.to_string(),
        result_type: value_type_name(compiled.result_type()),
        references: compiled.references().iter().cloned().collect(),
        value: expr_value_to_json(&evaluated),
    })
}

fn compute_computed_field(
    name: &str,
    compiled_computed: &BTreeMap<String, dadl_expressions::CompiledExpression>,
    context: &mut EvaluationContext,
    cache: &mut BTreeMap<String, ExprValue>,
) -> Result<ExprValue, ToolError> {
    if let Some(value) = cache.get(name) {
        return Ok(value.clone());
    }
    let compiled = compiled_computed.get(name).ok_or_else(|| {
        ToolError::new(
            "DADL_UNKNOWN_ENTITY",
            format!("unknown computed field `{name}`"),
        )
    })?;
    for reference in compiled.references() {
        if compiled_computed.contains_key(reference) && !cache.contains_key(reference) {
            compute_computed_field(reference, compiled_computed, context, cache)?;
        }
    }
    let value = compiled.evaluate(context).map_err(|error| {
        ToolError::new(
            "DADL_EVAL_ERROR",
            format!("computed field `{name}` failed: {error}"),
        )
    })?;
    context.insert(name.to_string(), value.clone());
    cache.insert(name.to_string(), value.clone());
    Ok(value)
}

fn convert_field_value(
    model: &ApplicationModel,
    field: &FieldModel,
    value: &Value,
    path: &str,
    depth: usize,
    visiting: &mut BTreeSet<String>,
) -> Result<ExprValue, ToolError> {
    if value.is_null() {
        if field.field_type == FieldType::Reference {
            let target = field.target.as_deref().ok_or_else(|| {
                ToolError::new(
                    "DADL_INVALID_CONTEXT",
                    format!("reference field `{path}` has no target entity"),
                )
            })?;
            return Ok(empty_reference_object(model, target, depth, visiting));
        }
        return Ok(ExprValue::Null);
    }
    let invalid = |expected: &str| {
        ToolError::new(
            "DADL_INVALID_CONTEXT",
            format!("context field `{path}` must be {expected}"),
        )
    };
    match field.field_type {
        FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum => value
            .as_str()
            .map(|text| ExprValue::String(text.to_string()))
            .ok_or_else(|| invalid("a string")),
        FieldType::Boolean => value
            .as_bool()
            .map(ExprValue::Boolean)
            .ok_or_else(|| invalid("a boolean")),
        FieldType::Integer => value
            .as_i64()
            .map(ExprValue::Integer)
            .ok_or_else(|| invalid("an integer")),
        FieldType::Decimal => {
            let text = if let Some(text) = value.as_str() {
                text.to_string()
            } else if value.is_number() {
                value.to_string()
            } else {
                return Err(invalid("a decimal string or number"));
            };
            Decimal::from_str(&text)
                .map(ExprValue::Decimal)
                .map_err(|error| {
                    ToolError::new(
                        "DADL_INVALID_CONTEXT",
                        format!("context field `{path}` has invalid decimal `{text}`: {error}"),
                    )
                })
        }
        FieldType::Date => value
            .as_str()
            .map(|text| ExprValue::Date(text.to_string()))
            .ok_or_else(|| invalid("a date string")),
        FieldType::Datetime => value
            .as_str()
            .map(|text| ExprValue::DateTime(text.to_string()))
            .ok_or_else(|| invalid("a datetime string")),
        FieldType::Reference => {
            let target = field.target.as_deref().ok_or_else(|| {
                ToolError::new(
                    "DADL_INVALID_CONTEXT",
                    format!("reference field `{path}` has no target entity"),
                )
            })?;
            let Some(target_entity) = model.entities.get(target) else {
                return Err(ToolError::new(
                    "DADL_INVALID_CONTEXT",
                    format!("reference field `{path}` targets unknown entity `{target}`"),
                ));
            };
            let Some(object) = value.as_object() else {
                return Err(invalid("an object or null"));
            };
            if depth >= 8 || visiting.contains(target) {
                return Ok(empty_reference_object(model, target, depth, visiting));
            }
            for key in object.keys() {
                if !target_entity.fields.contains_key(key) {
                    return Err(ToolError::new(
                        "DADL_INVALID_CONTEXT",
                        format!("unknown context field `{path}.{key}`"),
                    ));
                }
            }
            visiting.insert(target.to_string());
            let converted =
                convert_reference_object(model, target_entity, object, path, depth, visiting)?;
            visiting.remove(target);
            Ok(converted)
        }
    }
}

fn convert_reference_object(
    model: &ApplicationModel,
    entity: &EntityModel,
    object: &Map<String, Value>,
    path: &str,
    depth: usize,
    visiting: &mut BTreeSet<String>,
) -> Result<ExprValue, ToolError> {
    let mut fields = BTreeMap::new();
    for (field_name, field_model) in &entity.fields {
        let raw = object.get(field_name).cloned().unwrap_or(Value::Null);
        let value = convert_field_value(
            model,
            field_model,
            &raw,
            &format!("{path}.{field_name}"),
            depth + 1,
            visiting,
        )?;
        fields.insert(field_name.clone(), value);
    }
    Ok(ExprValue::Object(fields))
}

fn empty_reference_object(
    model: &ApplicationModel,
    target: &str,
    depth: usize,
    visiting: &BTreeSet<String>,
) -> ExprValue {
    let Some(entity) = model.entities.get(target) else {
        return ExprValue::Object(BTreeMap::new());
    };
    let mut fields = BTreeMap::new();
    for (field_name, field_model) in &entity.fields {
        let value = if field_model.field_type == FieldType::Reference
            && depth < 8
            && let Some(next_target) = field_model.target.as_deref()
            && !visiting.contains(next_target)
        {
            let mut next_visiting = visiting.clone();
            next_visiting.insert(next_target.to_string());
            empty_reference_object(model, next_target, depth + 1, &next_visiting)
        } else {
            ExprValue::Null
        };
        fields.insert(field_name.clone(), value);
    }
    ExprValue::Object(fields)
}

fn value_type_name(value_type: &ValueType) -> String {
    match value_type {
        ValueType::Null => "null".to_string(),
        ValueType::Boolean => "boolean".to_string(),
        ValueType::Integer => "integer".to_string(),
        ValueType::Decimal => "decimal".to_string(),
        ValueType::String => "string".to_string(),
        ValueType::Date => "date".to_string(),
        ValueType::DateTime => "datetime".to_string(),
        ValueType::Object(fields) => {
            let entries: Vec<String> = fields
                .iter()
                .map(|(name, field_type)| format!("{name}: {}", value_type_name(field_type)))
                .collect();
            format!("object{{{}}}", entries.join(", "))
        }
    }
}

pub(crate) fn expr_value_to_json(value: &ExprValue) -> Value {
    match value {
        ExprValue::Null => Value::Null,
        ExprValue::Boolean(value) => Value::Bool(*value),
        ExprValue::Integer(value) => Value::Number((*value).into()),
        ExprValue::Decimal(value) => Value::String(value.to_string()),
        ExprValue::String(value) | ExprValue::Date(value) | ExprValue::DateTime(value) => {
            Value::String(value.clone())
        }
        ExprValue::Object(fields) => Value::Object(
            fields
                .iter()
                .map(|(name, value)| (name.clone(), expr_value_to_json(value)))
                .collect(),
        ),
    }
}
