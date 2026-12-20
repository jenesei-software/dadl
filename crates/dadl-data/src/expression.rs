use crate::error::DataError;
use crate::query::QueryPolicy;
use crate::record::{DataValue, Record};
use dadl_dependencies::DependencyGraph;
use dadl_expressions::{
    Decimal, EvaluationContext, ExprValue, ExpressionEngine, TypeEnvironment, ValueType,
};
use dadl_model::{ApplicationModel, EntityModel, FieldModel, FieldType};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::str::FromStr;
use uuid::Uuid;

const MAX_REFERENCE_DEPTH: usize = 8;

pub(crate) struct EntityComputed {
    graph: DependencyGraph,
}

pub(crate) type ComputedRuntimes = BTreeMap<String, EntityComputed>;

pub(crate) fn build_computed_runtimes(
    model: &ApplicationModel,
) -> Result<ComputedRuntimes, DataError> {
    let mut runtimes = BTreeMap::new();
    for (entity_name, entity) in &model.entities {
        if !entity.fields.values().any(|field| field.is_computed()) {
            continue;
        }
        let environment = computed_environment(model, entity_name).ok_or_else(|| {
            DataError::adapter_failure(format!(
                "missing computed expression environment for `{entity_name}`"
            ))
        })?;
        let mut definitions = Vec::new();
        for (field_name, field) in &entity.fields {
            let Some(expression) = &field.computed else {
                continue;
            };
            let compiled =
                ExpressionEngine::compile(expression, &environment).map_err(|error| {
                    DataError::adapter_failure(format!(
                        "invalid computed expression for `{entity_name}.{field_name}`: {error}"
                    ))
                })?;
            definitions.push((field_name.clone(), compiled));
        }
        let graph = DependencyGraph::build(definitions).map_err(|error| {
            DataError::adapter_failure(format!(
                "invalid computed dependency graph for `{entity_name}`: {error}"
            ))
        })?;
        runtimes.insert(entity_name.clone(), EntityComputed { graph });
    }
    Ok(runtimes)
}

/// Build the expression type environment for computed fields of one entity.
pub fn computed_environment(
    model: &ApplicationModel,
    entity_name: &str,
) -> Option<TypeEnvironment> {
    let entity = model.entities.get(entity_name)?;
    let mut environment = TypeEnvironment::new();
    let mut visiting = BTreeSet::new();
    visiting.insert(entity_name.to_string());
    for (field_name, field) in &entity.fields {
        environment.insert(
            field_name.clone(),
            computed_field_env_type(field, model, &mut visiting),
        );
    }
    Some(environment)
}

fn computed_field_env_type(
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
                    (
                        name.clone(),
                        computed_field_env_type(field_model, model, visiting),
                    )
                })
                .collect();
            visiting.remove(target);
            ValueType::Object(fields)
        }
    }
}

/// Build the expression type environment for permission `where` expressions:
/// stored fields (references expose `id` plus target stored fields), `actor {id,
/// role}`, and `record_id`.
pub fn policy_environment(model: &ApplicationModel, entity_name: &str) -> Option<TypeEnvironment> {
    policy_environment_from_entities(&model.entities, entity_name)
}

fn policy_environment_from_entities(
    entities: &BTreeMap<String, EntityModel>,
    entity_name: &str,
) -> Option<TypeEnvironment> {
    let entity = entities.get(entity_name)?;
    let mut environment = TypeEnvironment::new();
    let mut visiting = BTreeSet::new();
    visiting.insert(entity_name.to_string());
    for (field_name, field) in &entity.fields {
        if field.is_computed() {
            continue;
        }
        environment.insert(
            field_name.clone(),
            policy_field_env_type(entities, field, &mut visiting),
        );
    }
    let mut actor = BTreeMap::new();
    actor.insert("id".to_string(), ValueType::String);
    actor.insert("role".to_string(), ValueType::String);
    environment.insert("actor", ValueType::Object(actor));
    environment.insert("record_id".to_string(), ValueType::String);
    Some(environment)
}

fn policy_field_env_type(
    entities: &BTreeMap<String, EntityModel>,
    field: &FieldModel,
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
            let mut fields = BTreeMap::new();
            fields.insert("id".to_string(), ValueType::String);
            let Some(target) = field.target.as_deref() else {
                return ValueType::Object(fields);
            };
            let Some(target_entity) = entities.get(target) else {
                return ValueType::Object(fields);
            };
            if !visiting.insert(target.to_string()) {
                return ValueType::Object(fields);
            }
            for (name, field_model) in &target_entity.fields {
                if field_model.is_computed() {
                    continue;
                }
                fields.insert(
                    name.clone(),
                    policy_field_env_type(entities, field_model, visiting),
                );
            }
            visiting.remove(target);
            ValueType::Object(fields)
        }
    }
}

pub(crate) fn compile_policy_condition(
    model: &ApplicationModel,
    entity_name: &str,
    policy: &QueryPolicy,
) -> Result<dadl_expressions::CompiledExpression, DataError> {
    let environment =
        policy_environment(model, entity_name).ok_or_else(|| DataError::InvalidQuery {
            message: format!("missing policy expression environment for `{entity_name}`"),
        })?;
    let compiled =
        ExpressionEngine::compile(&policy.expression, &environment).map_err(|error| {
            DataError::InvalidQuery {
                message: format!("invalid query policy expression: {error}"),
            }
        })?;
    if *compiled.result_type() != ValueType::Boolean {
        return Err(DataError::InvalidQuery {
            message: "query policy expression must evaluate to boolean".to_string(),
        });
    }
    Ok(compiled)
}

pub(crate) fn evaluate_policy_condition(
    model: &ApplicationModel,
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    entity_name: &str,
    record: &Record,
    policy: &QueryPolicy,
    compiled: &dadl_expressions::CompiledExpression,
) -> bool {
    let Some(actor) = policy.actor_id.zip(policy.actor_role.clone()) else {
        return false;
    };
    let mut context = EvaluationContext::new();
    let Some(entity) = model.entities.get(entity_name) else {
        return false;
    };
    for (field_name, field) in &entity.fields {
        if field.is_computed() {
            continue;
        }
        let raw = record
            .fields
            .get(field_name)
            .cloned()
            .unwrap_or(DataValue::Null);
        let value = if field.field_type == FieldType::Reference {
            match policy_reference_value(model, tables, field, &raw, 0, &mut Vec::new()) {
                Ok(value) => value,
                Err(_) => return false,
            }
        } else {
            match data_value_to_expr(&raw) {
                Ok(value) => value,
                Err(_) => return false,
            }
        };
        context.insert(field_name.clone(), value);
    }
    let mut actor_object = BTreeMap::new();
    actor_object.insert("id".to_string(), ExprValue::String(actor.0.to_string()));
    actor_object.insert("role".to_string(), ExprValue::String(actor.1));
    context.insert("actor", ExprValue::Object(actor_object));
    context.insert("record_id", ExprValue::String(record.id.to_string()));
    matches!(compiled.evaluate(&context), Ok(ExprValue::Boolean(true)))
}

fn policy_reference_value(
    model: &ApplicationModel,
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    field: &FieldModel,
    raw: &DataValue,
    depth: usize,
    visiting: &mut Vec<(String, Uuid)>,
) -> Result<ExprValue, DataError> {
    let target = field.target.as_deref().ok_or_else(|| {
        DataError::schema_conflict(format!(
            "reference field `{}` has no target entity",
            field.id
        ))
    })?;
    match raw {
        DataValue::Null => Ok(null_policy_object(model, target)),
        DataValue::Uuid(id) => {
            if depth >= MAX_REFERENCE_DEPTH || visiting.contains(&(target.to_string(), *id)) {
                return Ok(null_policy_object(model, target));
            }
            let Some(record) = tables.get(target).and_then(|table| table.get(id)) else {
                return Ok(null_policy_object(model, target));
            };
            visiting.push((target.to_string(), *id));
            let object = policy_object(model, tables, target, record, depth + 1, visiting)?;
            visiting.pop();
            Ok(object)
        }
        _ => Err(DataError::schema_conflict(format!(
            "reference field `{}` must contain UUID values",
            field.id
        ))),
    }
}

fn policy_object(
    model: &ApplicationModel,
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    entity_name: &str,
    record: &Record,
    depth: usize,
    visiting: &mut Vec<(String, Uuid)>,
) -> Result<ExprValue, DataError> {
    let Some(entity) = model.entities.get(entity_name) else {
        return Ok(ExprValue::Object(BTreeMap::new()));
    };
    let mut fields = BTreeMap::new();
    fields.insert("id".to_string(), ExprValue::String(record.id.to_string()));
    for (field_name, field) in &entity.fields {
        if field.is_computed() {
            continue;
        }
        let raw = record
            .fields
            .get(field_name)
            .cloned()
            .unwrap_or(DataValue::Null);
        let value = if field.field_type == FieldType::Reference {
            policy_reference_value(model, tables, field, &raw, depth, visiting)?
        } else {
            data_value_to_expr(&raw)?
        };
        fields.insert(field_name.clone(), value);
    }
    Ok(ExprValue::Object(fields))
}

fn null_policy_object(model: &ApplicationModel, entity_name: &str) -> ExprValue {
    let mut visiting = BTreeSet::new();
    visiting.insert(entity_name.to_string());
    null_policy_object_inner(model, entity_name, 0, &mut visiting)
}

fn null_policy_object_inner(
    model: &ApplicationModel,
    entity_name: &str,
    depth: usize,
    visiting: &mut BTreeSet<String>,
) -> ExprValue {
    let Some(entity) = model.entities.get(entity_name) else {
        return ExprValue::Object(BTreeMap::new());
    };
    let mut fields = BTreeMap::new();
    fields.insert("id".to_string(), ExprValue::Null);
    for (field_name, field) in &entity.fields {
        if field.is_computed() {
            continue;
        }
        let value = if field.field_type == FieldType::Reference {
            match field.target.as_deref() {
                Some(target) if depth < MAX_REFERENCE_DEPTH && !visiting.contains(target) => {
                    visiting.insert(target.to_string());
                    let value = null_policy_object_inner(model, target, depth + 1, visiting);
                    visiting.remove(target);
                    value
                }
                _ => ExprValue::Null,
            }
        } else {
            ExprValue::Null
        };
        fields.insert(field_name.clone(), value);
    }
    ExprValue::Object(fields)
}

/// Recomputable values for materialized computed fields keyed by `(entity, record_id)`.
pub type MaterializedFieldValues = BTreeMap<(String, Uuid), BTreeMap<String, DataValue>>;

/// Evaluate all explicitly materialized computed fields for every record in the
/// active model's tables. The result maps `(entity, record_id)` to computed field
/// values that adapters persist in physical columns.
pub fn evaluate_materialized_fields(
    model: &ApplicationModel,
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
) -> Result<MaterializedFieldValues, DataError> {
    let has_materialized = model.entities.values().any(|entity| {
        entity
            .fields
            .values()
            .any(FieldModel::is_materialized_computed)
    });
    if !has_materialized {
        return Ok(BTreeMap::new());
    }
    let runtimes = build_computed_runtimes(model)?;
    let mut result = BTreeMap::new();
    for (entity_name, entity_model) in &model.entities {
        let materialized_names: Vec<&String> = entity_model
            .fields
            .iter()
            .filter(|(_, field)| field.is_materialized_computed())
            .map(|(name, _)| name)
            .collect();
        if materialized_names.is_empty() {
            continue;
        }
        let Some(table) = tables.get(entity_name) else {
            continue;
        };
        for (record_id, record) in table {
            let values = computed_values_for_record(model, tables, &runtimes, entity_name, record)?;
            let mut selected = BTreeMap::new();
            for name in &materialized_names {
                if let Some(value) = values.get(*name) {
                    selected.insert((*name).clone(), value.clone());
                }
            }
            result.insert((entity_name.clone(), *record_id), selected);
        }
    }
    Ok(result)
}

/// Evaluate materialized computed fields only for `seeds` plus records that
/// transitively reference them through reference-field edges. Intermediate entities
/// without materialized fields are still traversed so nested dependency chains are
/// invalidated.
pub fn evaluate_materialized_fields_for_records(
    model: &ApplicationModel,
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    seeds: &BTreeSet<(String, Uuid)>,
) -> Result<MaterializedFieldValues, DataError> {
    if seeds.is_empty() {
        return Ok(BTreeMap::new());
    }
    let has_materialized = model.entities.values().any(|entity| {
        entity
            .fields
            .values()
            .any(FieldModel::is_materialized_computed)
    });
    if !has_materialized {
        return Ok(BTreeMap::new());
    }
    let affected = affected_records_through_references(model, tables, seeds);
    let runtimes = build_computed_runtimes(model)?;
    let mut result = BTreeMap::new();
    for (entity_name, record_id) in &affected {
        let Some(entity_model) = model.entities.get(entity_name) else {
            continue;
        };
        let materialized_names: Vec<&String> = entity_model
            .fields
            .iter()
            .filter(|(_, field)| field.is_materialized_computed())
            .map(|(name, _)| name)
            .collect();
        if materialized_names.is_empty() {
            continue;
        }
        let Some(record) = tables
            .get(entity_name)
            .and_then(|table| table.get(record_id))
        else {
            continue;
        };
        let values = computed_values_for_record(model, tables, &runtimes, entity_name, record)?;
        let mut selected = BTreeMap::new();
        for name in &materialized_names {
            if let Some(value) = values.get(*name) {
                selected.insert((*name).clone(), value.clone());
            }
        }
        result.insert((entity_name.clone(), *record_id), selected);
    }
    Ok(result)
}

fn affected_records_through_references(
    model: &ApplicationModel,
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    seeds: &BTreeSet<(String, Uuid)>,
) -> BTreeSet<(String, Uuid)> {
    let mut reverse_edges: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (entity_name, entity_model) in &model.entities {
        for (field_name, field) in &entity_model.fields {
            if field.is_computed() || field.field_type != FieldType::Reference {
                continue;
            }
            if let Some(target) = &field.target {
                reverse_edges
                    .entry(target.clone())
                    .or_default()
                    .push((entity_name.clone(), field_name.clone()));
            }
        }
    }
    let mut affected = seeds.clone();
    let mut queue: VecDeque<(String, Uuid)> = seeds.iter().cloned().collect();
    while let Some((entity_name, record_id)) = queue.pop_front() {
        let Some(edges) = reverse_edges.get(&entity_name) else {
            continue;
        };
        for (child_entity, field_name) in edges {
            let Some(table) = tables.get(child_entity) else {
                continue;
            };
            for (child_id, record) in table {
                let key = (child_entity.clone(), *child_id);
                if affected.contains(&key) {
                    continue;
                }
                if record.fields.get(field_name) == Some(&DataValue::Uuid(record_id)) {
                    affected.insert(key);
                    queue.push_back((child_entity.clone(), *child_id));
                }
            }
        }
    }
    affected
}

pub(crate) fn computed_values_for_record(
    model: &ApplicationModel,
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    runtimes: &ComputedRuntimes,
    entity_name: &str,
    record: &Record,
) -> Result<BTreeMap<String, DataValue>, DataError> {
    let mut visiting = Vec::new();
    let (_, computed) = evaluate_entity_object(
        model,
        tables,
        runtimes,
        entity_name,
        record,
        0,
        &mut visiting,
    )?;
    computed
        .into_iter()
        .map(|(name, value)| Ok((name, expr_value_to_data_value(&value)?)))
        .collect()
}

fn evaluate_entity_object(
    model: &ApplicationModel,
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    runtimes: &ComputedRuntimes,
    entity_name: &str,
    record: &Record,
    depth: usize,
    visiting: &mut Vec<(String, Uuid)>,
) -> Result<(ExprValue, BTreeMap<String, ExprValue>), DataError> {
    let entity = model.entities.get(entity_name).ok_or_else(|| {
        DataError::adapter_failure(format!(
            "entity `{entity_name}` is not part of the active model"
        ))
    })?;
    let mut base = EvaluationContext::new();
    for (field_name, field) in &entity.fields {
        if field.is_computed() {
            continue;
        }
        let raw = record
            .fields
            .get(field_name)
            .cloned()
            .unwrap_or(DataValue::Null);
        let value = if field.field_type == FieldType::Reference {
            resolve_reference(model, tables, runtimes, field, raw, depth, visiting)?
        } else {
            data_value_to_expr(&raw)?
        };
        base.insert(field_name.clone(), value);
    }
    let computed_values = if let Some(runtime) = runtimes.get(entity_name) {
        runtime
            .graph
            .compute_all(&base)
            .map_err(|error| {
                DataError::adapter_failure(format!(
                    "computed evaluation failed for `{entity_name}`: {error}"
                ))
            })?
            .computed_values()
            .clone()
    } else {
        BTreeMap::new()
    };
    let mut object_fields = BTreeMap::new();
    for (field_name, field) in &entity.fields {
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
    Ok((ExprValue::Object(object_fields), computed_values))
}

fn resolve_reference(
    model: &ApplicationModel,
    tables: &BTreeMap<String, BTreeMap<Uuid, Record>>,
    runtimes: &ComputedRuntimes,
    field: &FieldModel,
    raw: DataValue,
    depth: usize,
    visiting: &mut Vec<(String, Uuid)>,
) -> Result<ExprValue, DataError> {
    let target_name = field.target.clone().ok_or_else(|| {
        DataError::schema_conflict(format!("reference field `{}` has no target", field.id))
    })?;
    match raw {
        DataValue::Null => Ok(null_entity_object(model, &target_name)),
        DataValue::Uuid(id) => {
            if depth >= MAX_REFERENCE_DEPTH || visiting.contains(&(target_name.clone(), id)) {
                return Ok(null_entity_object(model, &target_name));
            }
            let Some(record) = tables.get(&target_name).and_then(|table| table.get(&id)) else {
                return Ok(null_entity_object(model, &target_name));
            };
            visiting.push((target_name.clone(), id));
            let (object, _) = evaluate_entity_object(
                model,
                tables,
                runtimes,
                &target_name,
                record,
                depth + 1,
                visiting,
            )?;
            visiting.pop();
            Ok(object)
        }
        _ => Err(DataError::schema_conflict(format!(
            "reference field `{}` expected UUID value",
            field.id
        ))),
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
        let value = if field.field_type == FieldType::Reference {
            match field.target.as_deref() {
                Some(target) if depth < MAX_REFERENCE_DEPTH && !visiting.contains(target) => {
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

pub(crate) fn data_value_to_expr(value: &DataValue) -> Result<ExprValue, DataError> {
    match value {
        DataValue::Null => Ok(ExprValue::Null),
        DataValue::Boolean(value) => Ok(ExprValue::Boolean(*value)),
        DataValue::Integer(value) => Ok(ExprValue::Integer(*value)),
        DataValue::Decimal(value) => {
            Decimal::from_str(value)
                .map(ExprValue::Decimal)
                .map_err(|error| {
                    DataError::adapter_failure(format!("invalid decimal `{value}`: {error}"))
                })
        }
        DataValue::String(value) => Ok(ExprValue::String(value.clone())),
        DataValue::Date(value) => Ok(ExprValue::Date(value.clone())),
        DataValue::DateTime(value) => Ok(ExprValue::DateTime(value.clone())),
        DataValue::Uuid(value) => Ok(ExprValue::String(value.to_string())),
    }
}

pub(crate) fn expr_value_to_data_value(value: &ExprValue) -> Result<DataValue, DataError> {
    match value {
        ExprValue::Null => Ok(DataValue::Null),
        ExprValue::Boolean(value) => Ok(DataValue::Boolean(*value)),
        ExprValue::Integer(value) => Ok(DataValue::Integer(*value)),
        ExprValue::Decimal(value) => Ok(DataValue::Decimal(value.to_string())),
        ExprValue::String(value) => Ok(DataValue::String(value.clone())),
        ExprValue::Date(value) => Ok(DataValue::Date(value.clone())),
        ExprValue::DateTime(value) => Ok(DataValue::DateTime(value.clone())),
        ExprValue::Object(_) => Err(DataError::adapter_failure(
            "computed query field evaluated to an object value",
        )),
    }
}
