use crate::error::{ApiError, RuntimeError};
use crate::runtime::Runtime;
use axum::http::HeaderMap;
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use dadl_analyzer::policy_type_environment;
use dadl_data::{DataValue, StoragePort};
use dadl_expressions::{CompiledExpression, ExpressionEngine};
use dadl_model::{ActionPolicyModel, ApplicationModel, PermissionAction, PermissionsModel};
use sha2::{Digest, Sha256};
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
    let permissions_enabled = runtime.model().permissions.is_some();
    let result = authorize_inner(runtime, storage, headers, entity, action).await;
    if permissions_enabled {
        let outcome = if result.is_ok() { "allowed" } else { "denied" };
        runtime
            .inner
            .metrics
            .record_policy_decision(entity, action.as_name(), outcome);
    }
    result
}

async fn authorize_inner(
    runtime: &Runtime,
    storage: &mut dyn StoragePort,
    headers: &HeaderMap,
    entity: &str,
    action: PermissionAction,
) -> Result<Option<Authorization>, ApiError> {
    let actor_id = resolve_actor_id(runtime, storage, headers).await?;
    let model = runtime.model();
    let Some(permissions) = model.permissions.as_ref() else {
        return Ok(None);
    };
    let actor_id = actor_id.ok_or_else(|| {
        ApiError::unauthenticated("missing actor credential for permissions-enabled model")
    })?;
    let actor = resolve_actor(storage, &model, permissions, actor_id).await?;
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
            let environment = policy_type_environment(&model, entity).ok_or_else(|| {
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

/// Resolve the current actor identity for hints/UI endpoints, treating missing or
/// invalid credentials as unauthenticated instead of returning an error.
pub(crate) async fn resolve_identity(
    runtime: &Runtime,
    storage: &mut dyn StoragePort,
    headers: &HeaderMap,
) -> Result<Option<(Uuid, Option<String>)>, ApiError> {
    let actor_id = match resolve_actor_id(runtime, storage, headers).await {
        Ok(Some(actor_id)) => actor_id,
        Ok(None) | Err(_) => return Ok(None),
    };
    let model = runtime.model();
    let Some(permissions) = model.permissions.as_ref() else {
        return Ok(Some((actor_id, None)));
    };
    match resolve_actor(storage, &model, permissions, actor_id).await {
        Ok(actor) => Ok(Some((actor.id, Some(actor.role)))),
        Err(_) => Ok(None),
    }
}

pub(crate) fn bearer_auth_enabled(runtime: &Runtime) -> bool {
    let security = &runtime.inner.security;
    security.token_secret.is_some()
        || security.oidc_jwks_file.is_some()
        || security.oidc_jwks_url.is_some()
        || security.oidc_discovery_url.is_some()
}

pub(crate) fn token_hash(raw_token: &str) -> String {
    let digest = Sha256::digest(raw_token.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn locally_revoked(runtime: &Runtime, raw_token: &str, token_id: Option<&str>) -> bool {
    let statically_revoked =
        runtime.inner.security.revoked_tokens.iter().any(|entry| {
            entry == raw_token || token_id.is_some_and(|identifier| identifier == entry)
        });
    if statically_revoked {
        return true;
    }
    let revoked = runtime
        .inner
        .revoked_tokens
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    revoked.contains(raw_token) || token_id.is_some_and(|identifier| revoked.contains(identifier))
}

pub(crate) async fn token_is_revoked(
    runtime: &Runtime,
    storage: &mut dyn StoragePort,
    raw_token: &str,
    token_id: Option<&str>,
) -> Result<bool, ApiError> {
    if locally_revoked(runtime, raw_token, token_id) {
        return Ok(true);
    }
    let hash = token_hash(raw_token);
    storage
        .is_token_revoked(&hash, token_id)
        .await
        .map_err(ApiError::from_data_error)
}

pub(crate) fn revoke_bearer_token(runtime: &Runtime, raw_token: &str, token_id: Option<&str>) {
    let mut revoked = runtime
        .inner
        .revoked_tokens
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    revoked.insert(raw_token.to_string());
    if let Some(identifier) = token_id {
        revoked.insert(identifier.to_string());
    }
}

fn oidc_provider_error(message: String) -> ApiError {
    ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "OIDC_PROVIDER_ERROR",
        message,
    )
}

pub(crate) async fn authenticate_bearer(
    runtime: &Runtime,
    storage: &mut dyn StoragePort,
    headers: &HeaderMap,
) -> Result<(String, crate::token::TokenClaims), ApiError> {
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
    let security = &runtime.inner.security;
    let oidc_enabled = security.oidc_jwks_file.is_some()
        || security.oidc_jwks_url.is_some()
        || security.oidc_discovery_url.is_some();
    let claims = if token.starts_with("dadl1.") {
        let secret = security
            .token_secret
            .as_deref()
            .ok_or_else(|| ApiError::unauthenticated("HMAC token auth is not configured"))?;
        crate::token::verify_token(secret, token).map_err(ApiError::unauthenticated)?
    } else if oidc_enabled {
        let state = &runtime.inner.oidc;
        let first_jwks = state
            .jwks_json(security, false)
            .map_err(oidc_provider_error)?;
        match crate::oidc::verify_oidc_token(
            token,
            &first_jwks,
            security.oidc_issuer.as_deref(),
            security.oidc_audience.as_deref(),
        ) {
            Ok(claims) => claims,
            Err(first_error) => {
                if security.oidc_jwks_file.is_some() {
                    return Err(ApiError::unauthenticated(first_error));
                }
                let refreshed_jwks = state
                    .jwks_json(security, true)
                    .map_err(oidc_provider_error)?;
                crate::oidc::verify_oidc_token(
                    token,
                    &refreshed_jwks,
                    security.oidc_issuer.as_deref(),
                    security.oidc_audience.as_deref(),
                )
                .map_err(ApiError::unauthenticated)?
            }
        }
    } else {
        return Err(ApiError::unauthenticated(
            "token authentication is not configured",
        ));
    };
    if claims.token_type != crate::token::TOKEN_TYPE_ACCESS {
        return Err(ApiError::unauthenticated("token is not an access token"));
    }
    if token_is_revoked(runtime, storage, token, claims.token_id.as_deref()).await? {
        return Err(ApiError::unauthenticated("token has been revoked"));
    }
    Ok((token.to_string(), claims))
}

async fn resolve_actor_id(
    runtime: &Runtime,
    storage: &mut dyn StoragePort,
    headers: &HeaderMap,
) -> Result<Option<Uuid>, ApiError> {
    if bearer_auth_enabled(runtime) {
        let (_, claims) = authenticate_bearer(runtime, storage, headers).await?;
        return Ok(Some(claims.actor_id));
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
