use crate::error::ApiError;
use dadl_data::{DataValue, Record, StoragePort};
use dadl_dependencies::DependencyGraph;
use dadl_expressions::{
    Decimal, EvaluationContext, ExprValue, ExpressionEngine, TypeEnvironment, ValueType,
};
use dadl_model::{ApplicationModel, FieldModel, FieldType};
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;
use uuid::Uuid;

pub(crate) const MAX_REFERENCE_DEPTH: usize = 8;

#[derive(Debug, Clone)]
pub(crate) struct EntityComputed {
    pub(crate) graph: DependencyGraph,
}

pub(crate) struct EvaluatedEntity {
    pub(crate) object: ExprValue,
    pub(crate) computed: BTreeMap<String, ExprValue>,
}

pub(crate) fn build_computed_runtimes(
    model: &ApplicationModel,
) -> Result<BTreeMap<String, EntityComputed>, String> {
    let mut runtimes = BTreeMap::new();
    for (entity_name, entity) in &model.entities {
        let has_computed = entity.fields.values().any(|field| field.is_computed());
        if !has_computed {
            continue;
        }
        let environment = build_type_environment(model, entity_name);
        let mut definitions = Vec::new();
        for (field_name, field) in &entity.fields {
            let Some(expression) = &field.computed else {
                continue;
            };
            let compiled = ExpressionEngine::compile(expression, &environment)
                .map_err(|error| format!("entity `{entity_name}` field `{field_name}`: {error}"))?;
            definitions.push((field_name.clone(), compiled));
        }
        let graph = DependencyGraph::build(definitions)
            .map_err(|error| format!("entity `{entity_name}`: {error}"))?;
        runtimes.insert(entity_name.clone(), EntityComputed { graph });
    }
    Ok(runtimes)
}

fn build_type_environment(model: &ApplicationModel, entity_name: &str) -> TypeEnvironment {
    let mut environment = TypeEnvironment::new();
    let Some(entity) = model.entities.get(entity_name) else {
        return environment;
    };
    let mut visiting = BTreeSet::new();
    visiting.insert(entity_name.to_string());
    for (field_name, field) in &entity.fields {
        environment.insert(
            field_name.clone(),
            field_env_type(field, model, &mut visiting),
        );
    }
    environment
}

fn field_env_type(
    field: &FieldModel,
    model: &ApplicationModel,
    visiting: &mut BTreeSet<String>,
) -> ValueType {
    match field.field_type {
        FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum => {
            ValueType::String
        }
        FieldType::Integer => ValueType::Integer,
        FieldType::Decimal => ValueType::Decimal,
        FieldType::Boolean => ValueType::Boolean,
        FieldType::Date => ValueType::Date,
        FieldType::Datetime => ValueType::DateTime,
        FieldType::Reference => {
            let Some(target) = field.target.as_deref() else {
                return ValueType::Object(BTreeMap::new());
            };
            let Some(target_entity) = model.entities.get(target) else {
                return ValueType::Object(BTreeMap::new());
            };
            if !visiting.insert(target.to_string()) {
                return ValueType::Object(BTreeMap::new());
            }
            let fields = target_entity
                .fields
                .iter()
                .map(|(name, field_model)| {
                    (name.clone(), field_env_type(field_model, model, visiting))
                })
                .collect();
            visiting.remove(target);
            ValueType::Object(fields)
        }
    }
}

pub(crate) async fn evaluate_record(
    storage: &mut dyn StoragePort,
    model: &ApplicationModel,
    computed: &BTreeMap<String, EntityComputed>,
    entity_name: &str,
    record: &Record,
) -> Result<EvaluatedEntity, ApiError> {
    let mut visiting = Vec::new();
    evaluate_record_inner(
        storage,
        model,
        computed,
        entity_name,
        record,
        0,
        &mut visiting,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn evaluate_record_inner(
    storage: &mut dyn StoragePort,
    model: &ApplicationModel,
    computed: &BTreeMap<String, EntityComputed>,
    entity_name: &str,
    record: &Record,
    depth: usize,
    visiting: &mut Vec<(String, Uuid)>,
) -> Result<EvaluatedEntity, ApiError> {
    let entity_model = model.entities.get(entity_name).ok_or_else(|| {
        ApiError::from_data_error(dadl_data::DataError::SchemaConflict {
            message: format!("entity `{entity_name}` is not part of the active model"),
        })
    })?;
    let mut base = EvaluationContext::new();
    for (field_name, field) in &entity_model.fields {
        if field.is_computed() {
            continue;
        }
        let raw = record
            .fields
            .get(field_name)
            .cloned()
            .unwrap_or(DataValue::Null);
        let value = if field.field_type == FieldType::Reference {
            resolve_reference(storage, model, computed, field, raw, depth, visiting).await?
        } else {
            data_value_to_expr(&raw)?
        };
        base.insert(field_name.clone(), value);
    }

    let computed_values = if let Some(entity_computed) = computed.get(entity_name) {
        entity_computed
            .graph
            .compute_all(&base)
            .map_err(|error| ApiError::computed(format!("entity `{entity_name}`: {error}")))?
            .computed_values()
            .clone()
    } else {
        BTreeMap::new()
    };

    let mut object_fields = BTreeMap::new();
    for (field_name, field) in &entity_model.fields {
        let value = if field.is_computed() {
            computed_values
                .get(field_name)
                .cloned()
                .unwrap_or(ExprValue::Null)
        } else {
            base.get(field_name).cloned().unwrap_or(ExprValue::Null)
        };
        object_fields.insert(field_name.clone(), value);
    }

    Ok(EvaluatedEntity {
        object: ExprValue::Object(object_fields),
        computed: computed_values,
    })
}

async fn resolve_reference(
    storage: &mut dyn StoragePort,
    model: &ApplicationModel,
    computed: &BTreeMap<String, EntityComputed>,
    field: &FieldModel,
    raw: DataValue,
    depth: usize,
    visiting: &mut Vec<(String, Uuid)>,
) -> Result<ExprValue, ApiError> {
    let target_name = field.target.clone().ok_or_else(|| {
        ApiError::from_data_error(dadl_data::DataError::SchemaConflict {
            message: format!("reference field `{}` has no target", field.id),
        })
    })?;
    match raw {
        DataValue::Null => Ok(null_entity_object(model, &target_name)),
        DataValue::Uuid(id) => {
            if depth >= MAX_REFERENCE_DEPTH || visiting.contains(&(target_name.clone(), id)) {
                return Ok(null_entity_object(model, &target_name));
            }
            let target_record = storage
                .get(&target_name, id)
                .await
                .map_err(ApiError::from_data_error)?;
            let Some(target_record) = target_record else {
                return Ok(null_entity_object(model, &target_name));
            };
            visiting.push((target_name.clone(), id));
            let evaluated = Box::pin(evaluate_record_inner(
                storage,
                model,
                computed,
                &target_name,
                &target_record,
                depth + 1,
                visiting,
            ))
            .await?;
            visiting.pop();
            Ok(evaluated.object)
        }
        other => {
            let _ = other;
            Err(ApiError::from_data_error(
                dadl_data::DataError::SchemaConflict {
                    message: format!("reference field `{}` expected UUID value", field.id),
                },
            ))
        }
    }
}

fn null_entity_object(model: &ApplicationModel, entity_name: &str) -> ExprValue {
    let mut visiting = BTreeSet::new();
    visiting.insert(entity_name.to_string());
    null_entity_object_inner(model, entity_name, 0, &mut visiting)
}

fn null_entity_object_inner(
    model: &ApplicationModel,
    entity_name: &str,
    depth: usize,
    visiting: &mut BTreeSet<String>,
) -> ExprValue {
    let Some(entity) = model.entities.get(entity_name) else {
        return ExprValue::Object(BTreeMap::new());
    };
    let mut fields = BTreeMap::new();
    for (field_name, field) in &entity.fields {
        let value = if field.field_type == FieldType::Reference && depth < MAX_REFERENCE_DEPTH {
            match field.target.as_deref() {
                Some(target) if !visiting.contains(target) => {
                    visiting.insert(target.to_string());
                    let value = null_entity_object_inner(model, target, depth + 1, visiting);
                    visiting.remove(target);
                    value
                }
                Some(target) => shallow_null_object(model, target),
                None => ExprValue::Null,
            }
        } else {
            ExprValue::Null
        };
        fields.insert(field_name.clone(), value);
    }
    ExprValue::Object(fields)
}

fn shallow_null_object(model: &ApplicationModel, entity_name: &str) -> ExprValue {
    let fields = model
        .entities
        .get(entity_name)
        .map(|entity| {
            entity
                .fields
                .keys()
                .map(|field_name| (field_name.clone(), ExprValue::Null))
                .collect()
        })
        .unwrap_or_default();
    ExprValue::Object(fields)
}

pub(crate) fn data_value_to_expr(value: &DataValue) -> Result<ExprValue, ApiError> {
    match value {
        DataValue::Null => Ok(ExprValue::Null),
        DataValue::Boolean(value) => Ok(ExprValue::Boolean(*value)),
        DataValue::Integer(value) => Ok(ExprValue::Integer(*value)),
        DataValue::Decimal(value) => Decimal::from_str(value)
            .map(ExprValue::Decimal)
            .map_err(|error| ApiError::computed(format!("invalid decimal `{value}`: {error}"))),
        DataValue::String(value) => Ok(ExprValue::String(value.clone())),
        DataValue::Date(value) => Ok(ExprValue::Date(value.clone())),
        DataValue::DateTime(value) => Ok(ExprValue::DateTime(value.clone())),
        DataValue::Uuid(value) => Ok(ExprValue::String(value.to_string())),
    }
}

pub(crate) fn expr_value_to_json(value: &ExprValue) -> serde_json::Value {
    match value {
        ExprValue::Null => serde_json::Value::Null,
        ExprValue::Boolean(value) => serde_json::Value::Bool(*value),
        ExprValue::Integer(value) => serde_json::Value::Number((*value).into()),
        ExprValue::Decimal(value) => serde_json::Value::String(value.to_string()),
        ExprValue::String(value) | ExprValue::Date(value) | ExprValue::DateTime(value) => {
            serde_json::Value::String(value.clone())
        }
        ExprValue::Object(fields) => serde_json::Value::Object(
            fields
                .iter()
                .map(|(name, value)| (name.clone(), expr_value_to_json(value)))
                .collect(),
        ),
    }
}
