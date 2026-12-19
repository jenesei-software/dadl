use crate::access::{Actor, Authorization};
use crate::computed::data_value_to_expr;
use crate::error::ApiError;
use dadl_data::{DataError, DataValue, Record, StoragePort};
use dadl_expressions::{EvaluationContext, ExprValue};
use dadl_model::{ApplicationModel, FieldModel, FieldType};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

/// Evaluate the record-level `where` condition for one stored record.
pub(crate) async fn evaluate_record_policy(
    model: &ApplicationModel,
    authorization: &Authorization,
    storage: &mut dyn StoragePort,
    entity: &str,
    record: &Record,
) -> Result<bool, ApiError> {
    let Some(condition) = &authorization.condition else {
        return Ok(true);
    };
    let Some(actor) = &authorization.actor else {
        return Ok(false);
    };
    let context =
        build_policy_context(storage, model, entity, record, Some(actor), record.id).await?;
    match condition.evaluate(&context) {
        Ok(ExprValue::Boolean(allowed)) => Ok(allowed),
        Ok(_) => Err(ApiError::forbidden(
            "record permission condition did not evaluate to boolean",
        )),
        Err(error) => Err(ApiError::forbidden(format!(
            "record permission evaluation failed: {error}"
        ))),
    }
}

/// Build the shared evaluation context for record policy conditions and workflow
/// guards: stored fields with resolved reference objects, `actor`, and `record_id`.
pub(crate) async fn build_policy_context(
    storage: &mut dyn StoragePort,
    model: &ApplicationModel,
    entity: &str,
    record: &Record,
    actor: Option<&Actor>,
    record_id: Uuid,
) -> Result<EvaluationContext, ApiError> {
    let Some(entity_model) = model.entities.get(entity) else {
        return Ok(EvaluationContext::new());
    };
    let mut context = EvaluationContext::new();
    for (field_name, field_model) in &entity_model.fields {
        if field_model.is_computed() {
            continue;
        }
        let raw = record
            .fields
            .get(field_name)
            .cloned()
            .unwrap_or(DataValue::Null);
        let value = if field_model.field_type == FieldType::Reference {
            Box::pin(reference_value(
                storage,
                model,
                field_model,
                &raw,
                0,
                &mut Vec::new(),
            ))
            .await?
        } else {
            data_value_to_expr(&raw)?
        };
        context.insert(field_name.clone(), value);
    }
    let mut actor_object = BTreeMap::new();
    match actor {
        Some(actor) => {
            actor_object.insert("id".to_string(), ExprValue::String(actor.id.to_string()));
            actor_object.insert("role".to_string(), ExprValue::String(actor.role.clone()));
        }
        None => {
            actor_object.insert("id".to_string(), ExprValue::Null);
            actor_object.insert("role".to_string(), ExprValue::Null);
        }
    }
    context.insert("actor", ExprValue::Object(actor_object));
    context.insert("record_id", ExprValue::String(record_id.to_string()));
    Ok(context)
}

async fn reference_value(
    storage: &mut dyn StoragePort,
    model: &ApplicationModel,
    field: &FieldModel,
    raw: &DataValue,
    depth: usize,
    visiting: &mut Vec<(String, Uuid)>,
) -> Result<ExprValue, ApiError> {
    let target = field.target.as_deref().ok_or_else(|| {
        ApiError::from_data_error(DataError::SchemaConflict {
            message: format!("reference field `{}` has no target entity", field.id),
        })
    })?;
    match raw {
        DataValue::Null => Ok(null_policy_object(model, target)),
        DataValue::Uuid(id) => {
            if depth >= 8 || visiting.contains(&(target.to_string(), *id)) {
                return Ok(null_policy_object(model, target));
            }
            let record = storage
                .get(target, *id)
                .await
                .map_err(ApiError::from_data_error)?;
            let Some(record) = record else {
                return Ok(null_policy_object(model, target));
            };
            visiting.push((target.to_string(), *id));
            let object = Box::pin(policy_object(
                storage,
                model,
                target,
                &record,
                depth + 1,
                visiting,
            ))
            .await?;
            visiting.pop();
            Ok(object)
        }
        _ => Err(ApiError::from_data_error(DataError::SchemaConflict {
            message: format!("reference field `{}` must contain UUID values", field.id),
        })),
    }
}

async fn policy_object(
    storage: &mut dyn StoragePort,
    model: &ApplicationModel,
    entity_name: &str,
    record: &Record,
    depth: usize,
    visiting: &mut Vec<(String, Uuid)>,
) -> Result<ExprValue, ApiError> {
    let Some(entity) = model.entities.get(entity_name) else {
        return Ok(ExprValue::Object(BTreeMap::new()));
    };
    let mut fields = BTreeMap::new();
    fields.insert("id".to_string(), ExprValue::String(record.id.to_string()));
    for (field_name, field_model) in &entity.fields {
        if field_model.is_computed() {
            continue;
        }
        let raw = record
            .fields
            .get(field_name)
            .cloned()
            .unwrap_or(DataValue::Null);
        let value = if field_model.field_type == FieldType::Reference {
            Box::pin(reference_value(
                storage,
                model,
                field_model,
                &raw,
                depth,
                visiting,
            ))
            .await?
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
    for (field_name, field_model) in &entity.fields {
        if field_model.is_computed() {
            continue;
        }
        let value = if field_model.field_type == FieldType::Reference {
            match field_model.target.as_deref() {
                Some(target) if depth < 8 && !visiting.contains(target) => {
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
