use crate::access::Actor;
use crate::error::ApiError;
use crate::policy::build_policy_context;
use dadl_analyzer::policy_type_environment;
use dadl_data::{ConstraintKind, DataError, DataValue, Record, RecordPatch, StoragePort};
use dadl_expressions::{ExprValue, ExpressionEngine};
use dadl_model::{ApplicationModel, DefaultValue, FieldType};
use std::collections::BTreeMap;

/// Applied workflow transition details returned for audit recording.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct WorkflowTransitionOutcome {
    pub(crate) from: String,
    pub(crate) to: String,
}

/// Apply workflow initial-state rules to fields before record creation.
pub(crate) fn apply_create_workflow(
    model: &ApplicationModel,
    entity: &str,
    fields: &mut BTreeMap<String, DataValue>,
) -> Result<(), ApiError> {
    let Some(workflow) = model.workflows.get(entity) else {
        return Ok(());
    };
    match fields.get(&workflow.field) {
        None | Some(DataValue::Null) => {
            fields.insert(
                workflow.field.clone(),
                DataValue::String(workflow.initial.clone()),
            );
            Ok(())
        }
        Some(DataValue::String(value)) if value == &workflow.initial => Ok(()),
        Some(DataValue::String(value)) => Err(ApiError::workflow_violation(format!(
            "record `{entity}` must start in workflow state `{}`, got `{value}`",
            workflow.initial
        ))),
        Some(_) => Err(ApiError::workflow_violation(format!(
            "record `{entity}` workflow field `{}` must be a string state",
            workflow.field
        ))),
    }
}

/// Validate a workflow state change, enforce its guard, and apply transition actions.
pub(crate) async fn apply_update_workflow(
    model: &ApplicationModel,
    storage: &mut dyn StoragePort,
    entity: &str,
    current: &Record,
    patch: &mut RecordPatch,
    actor: Option<&Actor>,
) -> Result<Option<WorkflowTransitionOutcome>, ApiError> {
    let Some(workflow) = model.workflows.get(entity) else {
        return Ok(None);
    };
    let Some(proposed) = patch.fields.get(&workflow.field) else {
        return Ok(None);
    };
    let new_state = match proposed {
        DataValue::String(value) => value.clone(),
        DataValue::Null => {
            return Err(ApiError::workflow_violation(format!(
                "workflow field `{}.{}` cannot be null",
                entity, workflow.field
            )));
        }
        _ => {
            return Err(ApiError::workflow_violation(format!(
                "workflow field `{}.{}` must be a string state",
                entity, workflow.field
            )));
        }
    };
    if let Some(field_model) = model
        .entities
        .get(entity)
        .and_then(|entity_model| entity_model.fields.get(&workflow.field))
        && let Some(values) = &field_model.values
        && !values.contains(&new_state)
    {
        return Err(ApiError::from_data_error(DataError::ConstraintViolation {
            kind: ConstraintKind::Check,
            message: format!(
                "invalid enum value `{new_state}` for `{entity}.{}`",
                workflow.field
            ),
        }));
    }
    let current_state = match current.fields.get(&workflow.field) {
        Some(DataValue::String(value)) => value.clone(),
        _ => {
            return Err(ApiError::invalid_transition(format!(
                "record `{entity}` has no workflow state for `{}`",
                workflow.field
            )));
        }
    };
    if new_state == current_state {
        return Ok(None);
    }
    let Some(transition) = workflow
        .transitions
        .iter()
        .find(|transition| transition.from == current_state && transition.to == new_state)
    else {
        return Err(ApiError::invalid_transition(format!(
            "transition from `{current_state}` to `{new_state}` is not allowed for `{entity}`"
        )));
    };
    if let Some(roles) = &transition.roles {
        let Some(actor) = actor else {
            return Err(ApiError::unauthenticated(
                "workflow transition requires an authenticated actor",
            ));
        };
        if !roles.iter().any(|role| role == "*" || role == &actor.role) {
            return Err(ApiError::forbidden(format!(
                "role `{}` is not allowed to transition `{entity}` from `{current_state}` to `{new_state}`",
                actor.role
            )));
        }
    }
    for (field, value) in &transition.set {
        patch
            .fields
            .insert(field.clone(), default_to_data_value(value));
    }
    let mut proposed_record = current.clone();
    for (field, value) in &patch.fields {
        proposed_record.fields.insert(field.clone(), value.clone());
    }
    for (field, expression) in &transition.set_expressions {
        let environment = policy_type_environment(model, entity).ok_or_else(|| {
            ApiError::workflow_violation(format!(
                "missing workflow set type environment for `{entity}`"
            ))
        })?;
        let compiled = ExpressionEngine::compile(expression, &environment).map_err(|error| {
            ApiError::workflow_violation(format!(
                "invalid workflow set expression for `{entity}.{field}`: {error}"
            ))
        })?;
        let context =
            build_policy_context(storage, model, entity, &proposed_record, actor, current.id)
                .await?;
        let value = match compiled.evaluate(&context) {
            Ok(value) => value,
            Err(error) => {
                return Err(ApiError::workflow_violation(format!(
                    "workflow set expression for `{entity}.{field}` failed: {error}"
                )));
            }
        };
        let field_type = model
            .entities
            .get(entity)
            .and_then(|entity_model| entity_model.fields.get(field))
            .map(|field_model| field_model.field_type)
            .ok_or_else(|| {
                ApiError::workflow_violation(format!(
                    "workflow set target `{entity}.{field}` is not declared"
                ))
            })?;
        let data_value = expr_to_data_value(value, field_type).map_err(|message| {
            ApiError::workflow_violation(format!(
                "workflow set expression for `{entity}.{field}` produced invalid value: {message}"
            ))
        })?;
        patch.fields.insert(field.clone(), data_value.clone());
        proposed_record.fields.insert(field.clone(), data_value);
    }
    if let Some(guard) = &transition.guard {
        let environment = policy_type_environment(model, entity).ok_or_else(|| {
            ApiError::workflow_violation(format!(
                "missing workflow guard type environment for `{entity}`"
            ))
        })?;
        let compiled = ExpressionEngine::compile(guard, &environment).map_err(|error| {
            ApiError::workflow_violation(format!(
                "invalid workflow guard for `{entity}` from `{current_state}` to `{new_state}`: {error}"
            ))
        })?;
        let context =
            build_policy_context(storage, model, entity, &proposed_record, actor, current.id)
                .await?;
        match compiled.evaluate(&context) {
            Ok(ExprValue::Boolean(true)) => {}
            Ok(ExprValue::Boolean(false)) => {
                return Err(ApiError::workflow_violation(format!(
                    "workflow transition guard failed for `{entity}` from `{current_state}` to `{new_state}`"
                )));
            }
            Ok(_) => {
                return Err(ApiError::workflow_violation(format!(
                    "workflow transition guard did not evaluate to boolean for `{entity}` from `{current_state}` to `{new_state}`"
                )));
            }
            Err(error) => {
                return Err(ApiError::workflow_violation(format!(
                    "workflow transition guard evaluation failed for `{entity}` from `{current_state}` to `{new_state}`: {error}"
                )));
            }
        }
    }
    Ok(Some(WorkflowTransitionOutcome {
        from: current_state,
        to: new_state,
    }))
}

fn expr_to_data_value(value: ExprValue, field_type: FieldType) -> Result<DataValue, String> {
    match (field_type, value) {
        (_, ExprValue::Null) => Ok(DataValue::Null),
        (
            FieldType::String | FieldType::Email | FieldType::Text | FieldType::Enum,
            ExprValue::String(value),
        ) => Ok(DataValue::String(value)),
        (FieldType::Integer, ExprValue::Integer(value)) => Ok(DataValue::Integer(value)),
        (FieldType::Decimal, ExprValue::Decimal(value)) => {
            Ok(DataValue::Decimal(value.to_string()))
        }
        (FieldType::Decimal, ExprValue::Integer(value)) => {
            Ok(DataValue::Decimal(value.to_string()))
        }
        (FieldType::Boolean, ExprValue::Boolean(value)) => Ok(DataValue::Boolean(value)),
        (FieldType::Date, ExprValue::Date(value)) => Ok(DataValue::Date(value)),
        (FieldType::Datetime, ExprValue::DateTime(value)) => Ok(DataValue::DateTime(value)),
        (field_type, value) => Err(format!(
            "expected {field_type:?}, got {}",
            expr_value_type_name(&value)
        )),
    }
}

fn expr_value_type_name(value: &ExprValue) -> &'static str {
    match value {
        ExprValue::Null => "null",
        ExprValue::Boolean(_) => "boolean",
        ExprValue::Integer(_) => "integer",
        ExprValue::Decimal(_) => "decimal",
        ExprValue::String(_) => "string",
        ExprValue::Date(_) => "date",
        ExprValue::DateTime(_) => "datetime",
        ExprValue::Object(_) => "object",
    }
}

fn default_to_data_value(value: &DefaultValue) -> DataValue {
    match value {
        DefaultValue::Boolean(value) => DataValue::Boolean(*value),
        DefaultValue::Integer(value) => DataValue::Integer(*value),
        DefaultValue::String(value) => DataValue::String(value.clone()),
        DefaultValue::Decimal(value) => DataValue::Decimal(value.clone()),
        DefaultValue::Date(value) => DataValue::Date(value.clone()),
        DefaultValue::DateTime(value) => DataValue::DateTime(value.clone()),
    }
}
