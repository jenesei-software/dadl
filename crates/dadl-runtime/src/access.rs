use crate::error::{ApiError, RuntimeError};
use crate::runtime::Runtime;
use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use dadl_analyzer::policy_type_environment;
use dadl_data::{DataValue, StoragePort};
use dadl_expressions::{CompiledExpression, ExpressionEngine};
use dadl_model::{ActionPolicyModel, ApplicationModel, PermissionAction, PermissionsModel};
use uuid::Uuid;

pub(crate) const ACTOR_HEADER: &str = "x-dadl-actor";

#[derive(Debug, Clone)]
pub(crate) struct Actor {
    pub(crate) id: Uuid,
    pub(crate) role: String,
}

#[derive(Debug, Clone)]
pub(crate) struct Authorization {
    pub(crate) actor: Option<Actor>,
    pub(crate) policy: Option<ActionPolicyModel>,
    pub(crate) condition: Option<CompiledExpression>,
}

impl Authorization {
    pub(crate) fn allowed_fields(&self) -> Option<&[String]> {
        self.policy
            .as_ref()
            .and_then(|policy| policy.fields.as_deref())
    }
}

/// Enforce the active model's permissions for one entity action.
///
/// Returns `Ok(None)` when the model does not declare permissions.
pub(crate) async fn authorize(
    runtime: &Runtime,
    storage: &mut dyn StoragePort,
    headers: &HeaderMap,
    entity: &str,
    action: PermissionAction,
) -> Result<Option<Authorization>, ApiError> {
    let actor_id = resolve_actor_id(runtime, headers)?;
    let Some(permissions) = runtime.model().permissions.as_ref() else {
        return Ok(None);
    };
    let actor_id = actor_id.ok_or_else(|| {
        ApiError::unauthenticated("missing actor credential for permissions-enabled model")
    })?;
    let actor = resolve_actor(storage, runtime.model(), permissions, actor_id).await?;
    let Some(policy) = permissions
        .policies
        .get(entity)
        .and_then(|policy| policy.policy(action))
        .cloned()
    else {
        return Err(ApiError::forbidden(format!(
            "no `{}` policy for entity `{entity}`",
            action.as_name()
        )));
    };
    if !policy
        .roles
        .iter()
        .any(|role| role == "*" || role == &actor.role)
    {
        return Err(ApiError::forbidden(format!(
            "role `{}` is not allowed to {} `{entity}`",
            actor.role,
            action.as_name()
        )));
    }
    let condition = match &policy.condition {
        Some(expression) => {
            let environment =
                policy_type_environment(runtime.model(), entity).ok_or_else(|| {
                    ApiError::from_runtime(RuntimeError::Computed(format!(
                        "missing policy type environment for `{entity}`"
                    )))
                })?;
            let compiled =
                ExpressionEngine::compile(expression, &environment).map_err(|error| {
                    ApiError::from_runtime(RuntimeError::Computed(format!(
                        "invalid policy condition for `{entity}.{}`: {error}",
                        action.as_name()
                    )))
                })?;
            Some(compiled)
        }
        None => None,
    };
    Ok(Some(Authorization {
        actor: Some(actor),
        policy: Some(policy),
        condition,
    }))
}

fn resolve_actor_id(runtime: &Runtime, headers: &HeaderMap) -> Result<Option<Uuid>, ApiError> {
    if let Some(secret) = runtime.inner.security.token_secret.as_deref() {
        let value = headers
            .get(AUTHORIZATION)
            .ok_or_else(|| ApiError::unauthenticated("missing `Authorization: Bearer` token"))?;
        let text = value
            .to_str()
            .map_err(|_| ApiError::unauthenticated("`Authorization` header is not valid UTF-8"))?;
        let token = text
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|token| !token.is_empty())
            .ok_or_else(|| {
                ApiError::unauthenticated("`Authorization` header must use `Bearer <token>`")
            })?;
        let actor_id =
            crate::token::verify_actor_token(secret, token).map_err(ApiError::unauthenticated)?;
        return Ok(Some(actor_id));
    }
    if runtime.model().permissions.is_none() {
        return Ok(None);
    }
    let Some(raw) = headers.get(ACTOR_HEADER) else {
        return Err(ApiError::unauthenticated("missing `X-DADL-Actor` header"));
    };
    let text = raw
        .to_str()
        .map_err(|_| ApiError::unauthenticated("`X-DADL-Actor` header is not valid UTF-8"))?;
    let actor_id = Uuid::parse_str(text.trim())
        .map_err(|_| ApiError::unauthenticated("`X-DADL-Actor` must be a UUID"))?;
    Ok(Some(actor_id))
}

async fn resolve_actor(
    storage: &mut dyn StoragePort,
    model: &ApplicationModel,
    permissions: &PermissionsModel,
    actor_id: Uuid,
) -> Result<Actor, ApiError> {
    let user = storage
        .get(&permissions.user_entity, actor_id)
        .await
        .map_err(ApiError::from_data_error)?
        .ok_or_else(|| ApiError::unauthenticated(format!("actor `{actor_id}` was not found")))?;
    let role_id = match user.fields.get(&permissions.role_field) {
        Some(DataValue::Uuid(id)) => *id,
        _ => return Err(ApiError::forbidden("actor has no role reference")),
    };
    let role_entity = model
        .entities
        .get(&permissions.user_entity)
        .and_then(|entity| entity.fields.get(&permissions.role_field))
        .and_then(|field| field.target.clone())
        .ok_or_else(|| ApiError::forbidden("permissions role field has no target entity"))?;
    let role = storage
        .get(&role_entity, role_id)
        .await
        .map_err(ApiError::from_data_error)?
        .ok_or_else(|| ApiError::forbidden(format!("role `{role_id}` was not found")))?;
    let role_name = match role.fields.get(&permissions.role_name_field) {
        Some(DataValue::String(name)) if !name.is_empty() => name.clone(),
        _ => return Err(ApiError::forbidden("actor role has no name")),
    };
    Ok(Actor {
        id: actor_id,
        role: role_name,
    })
}
