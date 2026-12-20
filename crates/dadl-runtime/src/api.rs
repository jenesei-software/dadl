use crate::access::Authorization;
use crate::access::authorize;
use crate::computed::evaluate_record;
use crate::error::ApiError;
use crate::json::{parse_fields, parse_query_body, record_to_json_filtered};
use crate::policy::evaluate_record_policy;
use crate::runtime::Runtime;
use crate::workflow::{apply_create_workflow, apply_update_workflow};
use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::{Path, Query as AxumQuery, State};
use axum::http::{HeaderMap, StatusCode};
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get, post};
use dadl_data::{
    DataError, Filter, NewRecord, NewWorkflowAuditEntry, PageRequest, Query, QueryPolicy, Record,
    RecordPatch, StoragePort, WorkflowAuditEntry,
};
use dadl_model::{ApplicationModel, EntityModel, PermissionAction};
use serde_json::{Value, json};
use std::collections::{BTreeSet, HashMap};
use uuid::Uuid;

pub fn router(runtime: Runtime) -> Router {
    let mut router = Router::new()
        .route("/health", get(health))
        .route("/metrics", get(metrics))
        .route("/api/model", get(model))
        .route(
            "/api/entities/{entity}",
            get(list_entity).post(create_entity),
        )
        .route("/api/entities/{entity}/query", post(query_entity))
        .route(
            "/api/entities/{entity}/{id}",
            get(read_entity).patch(update_entity).delete(delete_entity),
        )
        .route("/api/entities/{entity}/{id}/history", get(history_entity))
        .route("/api/auth/refresh", post(refresh_token))
        .route("/api/auth/revoke", post(revoke_token))
        .route("/api/auth/oidc/config", get(oidc_config))
        .route("/api/auth/oidc/exchange", post(oidc_exchange))
        .route("/api/auth/me", get(auth_me));
    if runtime.inner.security.dev_endpoints {
        let dev_router = Router::new()
            .route("/api/dev/templates", get(crate::dev::templates))
            .route("/api/dev/check", post(crate::dev::check))
            .route("/api/dev/graph", post(crate::dev::graph))
            .route("/api/dev/eval", post(crate::dev::eval))
            .route("/api/dev/complete", post(crate::dev::complete))
            .route("/api/dev/trace", post(crate::dev::trace))
            .route(
                "/api/dev/migrate/preview",
                post(crate::dev::migrate_preview),
            )
            .route("/api/dev/migrate/apply", post(crate::dev::migrate_apply))
            .layer(middleware::from_fn_with_state(
                runtime.clone(),
                crate::security::dev_auth_middleware,
            ));
        router = router.merge(dev_router);
    } else {
        router = router
            .route("/api/dev", any(crate::dev::disabled))
            .route("/api/dev/{*path}", any(crate::dev::disabled));
    }
    let router = router.with_state(runtime.clone());
    let router = router
        .layer(middleware::from_fn_with_state(
            runtime.clone(),
            crate::security::rate_limit_middleware,
        ))
        .layer(middleware::from_fn_with_state(
            runtime.clone(),
            crate::security::metrics_middleware,
        ));
    if let Some(cors) = crate::security::cors_layer(&runtime.inner.security.cors_origins) {
        router.layer(cors)
    } else {
        router
    }
}

async fn health() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

async fn metrics(State(runtime): State<Runtime>) -> Response {
    let mut lease = runtime.storage_lease().await;
    let pool = lease.as_port().pool_stats();
    (
        [(
            axum::http::header::CONTENT_TYPE,
            "text/plain; version=0.0.4; charset=utf-8",
        )],
        runtime.inner.metrics.render(pool),
    )
        .into_response()
}

async fn model(State(runtime): State<Runtime>) -> Json<ApplicationModel> {
    Json((*runtime.model()).clone())
}

async fn refresh_token(State(runtime): State<Runtime>, body: Bytes) -> Result<Response, ApiError> {
    let Some(secret) = runtime.inner.security.token_secret.as_deref() else {
        return Err(ApiError::new(
            StatusCode::NOT_IMPLEMENTED,
            "UNSUPPORTED_CAPABILITY",
            "token refresh requires `--token-secret`",
        ));
    };
    let body = parse_json_body(&body, false)?;
    let refresh = body
        .get("refresh_token")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .ok_or_else(|| ApiError::bad_request("INVALID_BODY", "`refresh_token` is required"))?;
    let claims = crate::token::verify_token(secret, refresh).map_err(ApiError::unauthenticated)?;
    if claims.token_type != crate::token::TOKEN_TYPE_REFRESH {
        return Err(ApiError::unauthenticated("token is not a refresh token"));
    }
    let mut lease = runtime.storage_lease().await;
    let storage = lease.as_port();
    if crate::access::token_is_revoked(&runtime, &mut *storage, refresh, claims.token_id.as_deref())
        .await?
    {
        return Err(ApiError::unauthenticated("token has been revoked"));
    }
    let hash = crate::access::token_hash(refresh);
    storage
        .begin_transaction()
        .await
        .map_err(ApiError::from_data_error)?;
    if let Err(error) = storage
        .revoke_token(&hash, claims.token_id.as_deref())
        .await
    {
        let _ = storage.rollback_transaction().await;
        return Err(ApiError::from_data_error(error));
    }
    if let Err(error) = storage.commit_transaction().await {
        return Err(ApiError::from_data_error(error));
    }
    crate::access::revoke_bearer_token(&runtime, refresh, claims.token_id.as_deref());
    let access_ttl = match runtime.inner.security.token_ttl_seconds {
        0 => 3600,
        value => value,
    };
    let refresh_ttl = match runtime.inner.security.refresh_ttl_seconds {
        0 => 86_400,
        value => value,
    };
    let access_token = crate::token::issue_actor_token(secret, claims.actor_id, Some(access_ttl))
        .map_err(ApiError::from_runtime)?;
    let refresh_token =
        crate::token::issue_refresh_token(secret, claims.actor_id, Some(refresh_ttl))
            .map_err(ApiError::from_runtime)?;
    Ok(Json(json!({
        "token_type": "Bearer",
        "access_token": access_token,
        "refresh_token": refresh_token,
        "expires_in": access_ttl,
        "actor_id": claims.actor_id.to_string(),
    }))
    .into_response())
}

async fn revoke_token(
    State(runtime): State<Runtime>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let mut lease = runtime.storage_lease().await;
    let storage = lease.as_port();
    let (raw_token, claims) =
        crate::access::authenticate_bearer(&runtime, &mut *storage, &headers).await?;
    let hash = crate::access::token_hash(&raw_token);
    storage
        .begin_transaction()
        .await
        .map_err(ApiError::from_data_error)?;
    if let Err(error) = storage
        .revoke_token(&hash, claims.token_id.as_deref())
        .await
    {
        let _ = storage.rollback_transaction().await;
        return Err(ApiError::from_data_error(error));
    }
    if let Err(error) = storage.commit_transaction().await {
        return Err(ApiError::from_data_error(error));
    }
    crate::access::revoke_bearer_token(&runtime, &raw_token, claims.token_id.as_deref());
    Ok(StatusCode::NO_CONTENT.into_response())
}

async fn auth_me(State(runtime): State<Runtime>, headers: HeaderMap) -> Json<Value> {
    let mut lease = runtime.storage_lease().await;
    let storage = lease.as_port();
    let identity = crate::access::resolve_identity(&runtime, &mut *storage, &headers)
        .await
        .ok()
        .flatten();
    let (actor_id, role) = match identity {
        Some((actor_id, role)) => (Some(actor_id), role),
        None => (None, None),
    };
    let model = runtime.model();
    let permissions_enabled = model.permissions.is_some();
    let mut actions = serde_json::Map::new();
    if let Some(permissions) = model.permissions.as_ref() {
        for (entity, policy) in &permissions.policies {
            let mut entity_actions = serde_json::Map::new();
            for action in [
                PermissionAction::Create,
                PermissionAction::Read,
                PermissionAction::Update,
                PermissionAction::Delete,
            ] {
                if let Some(action_policy) = policy.policy(action) {
                    let allowed = role.as_deref().is_some_and(|role| {
                        action_policy
                            .roles
                            .iter()
                            .any(|candidate| candidate == "*" || candidate == role)
                    });
                    entity_actions.insert(
                        action.as_name().to_string(),
                        json!({
                            "allowed": allowed,
                            "fields": action_policy.fields,
                        }),
                    );
                }
            }
            if !entity_actions.is_empty() {
                actions.insert(entity.clone(), Value::Object(entity_actions));
            }
        }
    }
    Json(json!({
        "authenticated": actor_id.is_some() || role.is_some(),
        "actor_id": actor_id.map(|id| id.to_string()),
        "role": role,
        "permissions_enabled": permissions_enabled,
        "actions": Value::Object(actions),
    }))
}

async fn oidc_config(State(runtime): State<Runtime>) -> Result<Json<Value>, ApiError> {
    runtime
        .inner
        .oidc
        .login_config(&runtime.inner.security)
        .map(Json)
        .map_err(|message| ApiError::new(StatusCode::BAD_GATEWAY, "OIDC_CONFIG_ERROR", message))
}

async fn oidc_exchange(
    State(runtime): State<Runtime>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let body = parse_json_body(&body, false)?;
    let Some(object) = body.as_object() else {
        return Err(ApiError::bad_request(
            "INVALID_BODY",
            "request body must be a JSON object",
        ));
    };
    let required = |field: &str| -> Result<String, ApiError> {
        object
            .get(field)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .ok_or_else(|| ApiError::bad_request("INVALID_BODY", format!("`{field}` is required")))
    };
    let code = required("code")?;
    let code_verifier = required("code_verifier")?;
    let redirect_uri = required("redirect_uri")?;
    runtime
        .inner
        .oidc
        .exchange_code(
            &runtime.inner.security,
            &code,
            &code_verifier,
            &redirect_uri,
        )
        .map(Json)
        .map_err(|message| ApiError::new(StatusCode::BAD_GATEWAY, "OIDC_EXCHANGE_FAILED", message))
}

fn entity_model(runtime: &Runtime, entity: &str) -> Result<EntityModel, ApiError> {
    runtime
        .model()
        .entities
        .get(entity)
        .cloned()
        .ok_or_else(|| ApiError::not_found(format!("entity `{entity}` was not found")))
}

fn parse_json_body(bytes: &Bytes, allow_empty: bool) -> Result<Value, ApiError> {
    if bytes.is_empty() {
        if allow_empty {
            return Ok(json!({}));
        }
        return Err(ApiError::bad_request(
            "INVALID_BODY",
            "request body is required",
        ));
    }
    serde_json::from_slice(bytes).map_err(|error| {
        ApiError::bad_request("INVALID_JSON", format!("invalid JSON body: {error}"))
    })
}

fn parse_id(value: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(value)
        .map_err(|error| ApiError::bad_request("INVALID_ID", format!("invalid record id: {error}")))
}

fn parse_version_param(params: &HashMap<String, String>) -> Result<i64, ApiError> {
    let Some(raw) = params.get("version") else {
        return Err(ApiError::bad_request(
            "INVALID_BODY",
            "missing required `version` query parameter",
        ));
    };
    raw.parse::<i64>()
        .map_err(|error| ApiError::bad_request("INVALID_BODY", format!("invalid version: {error}")))
}

fn parse_page_params(params: &HashMap<String, String>) -> Result<PageRequest, ApiError> {
    let limit = match params.get("limit") {
        Some(raw) => raw
            .parse::<u32>()
            .map_err(|error| ApiError::invalid_query(format!("invalid limit: {error}")))?,
        None => 50,
    };
    let offset = match params.get("offset") {
        Some(raw) => raw
            .parse::<u32>()
            .map_err(|error| ApiError::invalid_query(format!("invalid offset: {error}")))?,
        None => 0,
    };
    Ok(PageRequest::new(limit, offset))
}

fn check_write_fields(
    authorization: Option<&Authorization>,
    fields: &std::collections::BTreeMap<String, dadl_data::DataValue>,
) -> Result<(), ApiError> {
    if let Some(authorized) = authorization
        && let Some(allowed) = authorized.allowed_fields()
    {
        for field in fields.keys() {
            if !allowed.iter().any(|allowed_field| allowed_field == field) {
                return Err(ApiError::forbidden(format!(
                    "field `{field}` is not allowed for this action"
                )));
            }
        }
    }
    Ok(())
}

fn read_allowed_fields(
    runtime: &Runtime,
    authorization: Option<&Authorization>,
    entity: &str,
) -> Option<Vec<String>> {
    let actor = authorization?.actor.as_ref()?;
    let model = runtime.model();
    let permissions = model.permissions.as_ref()?;
    let policy = permissions
        .policies
        .get(entity)?
        .policy(PermissionAction::Read)?;
    if !policy
        .roles
        .iter()
        .any(|role| role == "*" || role == &actor.role)
    {
        return Some(Vec::new());
    }
    policy.fields.clone()
}

fn query_projection(
    runtime: &Runtime,
    entity: &str,
    entity_model: &EntityModel,
    allowed_fields: Option<&[String]>,
) -> Option<Vec<String>> {
    let allowed = allowed_fields?;
    let mut selected = BTreeSet::new();
    for name in allowed {
        if entity_model
            .fields
            .get(name)
            .is_some_and(|field| !field.is_computed())
        {
            selected.insert(name.clone());
        }
    }
    let computed = runtime.computed_runtimes();
    if let Some(entity_computed) = computed.get(entity) {
        for input in entity_computed.graph.external_inputs() {
            let root = input.split('.').next().unwrap_or(input);
            if entity_model
                .fields
                .get(root)
                .is_some_and(|field| !field.is_computed())
            {
                selected.insert(root.to_string());
            }
        }
    }
    Some(selected.into_iter().collect())
}

fn collect_filter_fields(filter: &Filter, fields: &mut Vec<String>) {
    match filter {
        Filter::Compare { field, .. } | Filter::In { field, .. } | Filter::IsNull { field, .. } => {
            fields.push(field.clone())
        }
        Filter::And(items) | Filter::Or(items) => {
            for item in items {
                collect_filter_fields(item, fields);
            }
        }
        Filter::Not(inner) => collect_filter_fields(inner, fields),
    }
}

fn check_query_fields(
    authorization: Option<&Authorization>,
    query: &Query,
) -> Result<(), ApiError> {
    if let Some(authorized) = authorization
        && let Some(allowed) = authorized.allowed_fields()
    {
        let mut fields: Vec<String> = query.sort.iter().map(|sort| sort.field.clone()).collect();
        if let Some(filter) = &query.filter {
            collect_filter_fields(filter, &mut fields);
        }
        for field in fields {
            if !allowed.iter().any(|allowed_field| allowed_field == &field) {
                return Err(ApiError::forbidden(format!(
                    "field `{field}` is not allowed for read"
                )));
            }
        }
    }
    Ok(())
}

async fn insert_transaction(
    storage: &mut dyn StoragePort,
    entity: &str,
    record: NewRecord,
) -> Result<Record, ApiError> {
    storage
        .begin_transaction()
        .await
        .map_err(ApiError::from_data_error)?;
    match storage.insert(entity, record).await {
        Ok(record) => {
            storage
                .commit_transaction()
                .await
                .map_err(ApiError::from_data_error)?;
            Ok(record)
        }
        Err(error) => {
            let _ = storage.rollback_transaction().await;
            Err(ApiError::from_data_error(error))
        }
    }
}

async fn update_transaction(
    storage: &mut dyn StoragePort,
    model: &ApplicationModel,
    authorization: Option<&Authorization>,
    entity: &str,
    id: Uuid,
    version: i64,
    mut patch: RecordPatch,
) -> Result<Record, ApiError> {
    storage
        .begin_transaction()
        .await
        .map_err(ApiError::from_data_error)?;
    let result = async {
        let current = storage
            .get(entity, id)
            .await
            .map_err(ApiError::from_data_error)?
            .ok_or_else(|| {
                ApiError::not_found(format!("record `{entity}` `{id}` was not found"))
            })?;
        if current.version != version {
            return Err(ApiError::from_data_error(DataError::ConcurrencyConflict {
                entity: entity.to_string(),
                id,
                expected_version: version,
                actual_version: Some(current.version),
            }));
        }
        if let Some(authorized) = authorization
            && !evaluate_record_policy(model, authorized, storage, entity, &current).await?
        {
            return Err(ApiError::forbidden(format!(
                "record `{entity}` `{id}` is not accessible by this policy"
            )));
        }
        let actor = authorization.and_then(|authorized| authorized.actor.as_ref());
        let transition =
            apply_update_workflow(model, storage, entity, &current, &mut patch, actor).await?;
        let record = storage
            .update(entity, id, version, patch)
            .await
            .map_err(ApiError::from_data_error)?;
        if let Some(transition) = transition {
            storage
                .append_workflow_audit(NewWorkflowAuditEntry {
                    entity: entity.to_string(),
                    record_id: id,
                    from_state: transition.from,
                    to_state: transition.to,
                    actor_id: actor.map(|actor| actor.id),
                    actor_role: actor.map(|actor| actor.role.clone()),
                })
                .await
                .map_err(ApiError::from_data_error)?;
        }
        Ok(record)
    }
    .await;
    match result {
        Ok(record) => {
            storage
                .commit_transaction()
                .await
                .map_err(ApiError::from_data_error)?;
            Ok(record)
        }
        Err(error) => {
            let _ = storage.rollback_transaction().await;
            Err(error)
        }
    }
}

async fn delete_transaction(
    storage: &mut dyn StoragePort,
    model: &ApplicationModel,
    authorization: Option<&Authorization>,
    entity: &str,
    id: Uuid,
    version: i64,
) -> Result<(), ApiError> {
    storage
        .begin_transaction()
        .await
        .map_err(ApiError::from_data_error)?;
    let result = async {
        let current = storage
            .get(entity, id)
            .await
            .map_err(ApiError::from_data_error)?
            .ok_or_else(|| {
                ApiError::not_found(format!("record `{entity}` `{id}` was not found"))
            })?;
        if current.version != version {
            return Err(ApiError::from_data_error(DataError::ConcurrencyConflict {
                entity: entity.to_string(),
                id,
                expected_version: version,
                actual_version: Some(current.version),
            }));
        }
        if let Some(authorized) = authorization
            && !evaluate_record_policy(model, authorized, storage, entity, &current).await?
        {
            return Err(ApiError::forbidden(format!(
                "record `{entity}` `{id}` is not accessible by this policy"
            )));
        }
        storage
            .delete(entity, id, version)
            .await
            .map_err(ApiError::from_data_error)
    }
    .await;
    match result {
        Ok(()) => {
            storage
                .commit_transaction()
                .await
                .map_err(ApiError::from_data_error)?;
            Ok(())
        }
        Err(error) => {
            let _ = storage.rollback_transaction().await;
            Err(error)
        }
    }
}

async fn create_entity(
    State(runtime): State<Runtime>,
    Path(entity): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    let entity_model = entity_model(&runtime, &entity)?;
    let mut lease = runtime.storage_lease().await;
    let storage = lease.as_port();
    let authorization = authorize(
        &runtime,
        &mut *storage,
        &headers,
        &entity,
        PermissionAction::Create,
    )
    .await?;
    let body = parse_json_body(&body, false)?;
    let fields_value = body
        .get("fields")
        .ok_or_else(|| ApiError::bad_request("INVALID_BODY", "`fields` is required"))?;
    let mut fields = parse_fields(&entity_model, fields_value)?;
    check_write_fields(authorization.as_ref(), &fields)?;
    apply_create_workflow(&runtime.model(), &entity, &mut fields)?;
    let extra = body.get("extra").cloned().unwrap_or_else(|| json!({}));
    let new_record = NewRecord::new(fields).with_extra(extra);
    let record_result = insert_transaction(&mut *storage, &entity, new_record).await;
    runtime
        .inner
        .metrics
        .record_entity_operation("create", record_result.is_ok());
    let record = record_result?;
    let evaluated = evaluate_record(
        &mut *storage,
        &runtime.model(),
        runtime.computed_runtimes().as_ref(),
        &entity,
        &record,
    )
    .await?;
    let allowed = read_allowed_fields(&runtime, authorization.as_ref(), &entity);
    Ok((
        StatusCode::CREATED,
        Json(record_to_json_filtered(
            &record,
            &entity_model,
            &evaluated.computed,
            allowed.as_deref(),
        )),
    )
        .into_response())
}

async fn read_entity(
    State(runtime): State<Runtime>,
    Path((entity, id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let entity_model = entity_model(&runtime, &entity)?;
    let id = parse_id(&id)?;
    let mut lease = runtime.storage_lease().await;
    let storage = lease.as_port();
    let authorization = authorize(
        &runtime,
        &mut *storage,
        &headers,
        &entity,
        PermissionAction::Read,
    )
    .await?;
    let record_result = storage
        .get(&entity, id)
        .await
        .map_err(ApiError::from_data_error);
    runtime
        .inner
        .metrics
        .record_entity_operation("read", matches!(&record_result, Ok(Some(_))));
    let record = record_result?
        .ok_or_else(|| ApiError::not_found(format!("record `{entity}` `{id}` was not found")))?;
    if let Some(authorized) = authorization.as_ref()
        && !evaluate_record_policy(
            &runtime.model(),
            authorized,
            &mut *storage,
            &entity,
            &record,
        )
        .await?
    {
        return Err(ApiError::forbidden(format!(
            "record `{entity}` `{id}` is not accessible by this policy"
        )));
    }
    let evaluated = evaluate_record(
        &mut *storage,
        &runtime.model(),
        runtime.computed_runtimes().as_ref(),
        &entity,
        &record,
    )
    .await?;
    let allowed = authorization
        .as_ref()
        .and_then(Authorization::allowed_fields);
    Ok(Json(record_to_json_filtered(
        &record,
        &entity_model,
        &evaluated.computed,
        allowed,
    ))
    .into_response())
}

async fn update_entity(
    State(runtime): State<Runtime>,
    Path((entity, id)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    let entity_model = entity_model(&runtime, &entity)?;
    let id = parse_id(&id)?;
    let mut lease = runtime.storage_lease().await;
    let storage = lease.as_port();
    let authorization = authorize(
        &runtime,
        &mut *storage,
        &headers,
        &entity,
        PermissionAction::Update,
    )
    .await?;
    let body = parse_json_body(&body, false)?;
    let Some(object) = body.as_object() else {
        return Err(ApiError::bad_request(
            "INVALID_BODY",
            "request body must be a JSON object",
        ));
    };
    let version = object
        .get("version")
        .and_then(Value::as_i64)
        .ok_or_else(|| ApiError::bad_request("INVALID_BODY", "`version` is required"))?;
    let fields = match object.get("fields") {
        Some(fields_value) => parse_fields(&entity_model, fields_value)?,
        None => Default::default(),
    };
    check_write_fields(authorization.as_ref(), &fields)?;
    let mut patch = RecordPatch::new(fields);
    if let Some(extra) = object.get("extra") {
        patch = patch.with_extra(extra.clone());
    }
    let record_result = update_transaction(
        &mut *storage,
        &runtime.model(),
        authorization.as_ref(),
        &entity,
        id,
        version,
        patch,
    )
    .await;
    runtime
        .inner
        .metrics
        .record_entity_operation("update", record_result.is_ok());
    let record = record_result?;
    let evaluated = evaluate_record(
        &mut *storage,
        &runtime.model(),
        runtime.computed_runtimes().as_ref(),
        &entity,
        &record,
    )
    .await?;
    let allowed = read_allowed_fields(&runtime, authorization.as_ref(), &entity);
    Ok(Json(record_to_json_filtered(
        &record,
        &entity_model,
        &evaluated.computed,
        allowed.as_deref(),
    ))
    .into_response())
}

async fn delete_entity(
    State(runtime): State<Runtime>,
    Path((entity, id)): Path<(String, String)>,
    headers: HeaderMap,
    AxumQuery(params): AxumQuery<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let _ = entity_model(&runtime, &entity)?;
    let id = parse_id(&id)?;
    let version = parse_version_param(&params)?;
    let mut lease = runtime.storage_lease().await;
    let storage = lease.as_port();
    let authorization = authorize(
        &runtime,
        &mut *storage,
        &headers,
        &entity,
        PermissionAction::Delete,
    )
    .await?;
    let delete_result = delete_transaction(
        &mut *storage,
        &runtime.model(),
        authorization.as_ref(),
        &entity,
        id,
        version,
    )
    .await;
    runtime
        .inner
        .metrics
        .record_entity_operation("delete", delete_result.is_ok());
    delete_result?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

async fn history_entity(
    State(runtime): State<Runtime>,
    Path((entity, id)): Path<(String, String)>,
    headers: HeaderMap,
    AxumQuery(params): AxumQuery<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let _ = entity_model(&runtime, &entity)?;
    let id = parse_id(&id)?;
    let page_request = parse_page_params(&params)?;
    let mut lease = runtime.storage_lease().await;
    let storage = lease.as_port();
    let authorization = authorize(
        &runtime,
        &mut *storage,
        &headers,
        &entity,
        PermissionAction::Read,
    )
    .await?;
    let record = storage
        .get(&entity, id)
        .await
        .map_err(ApiError::from_data_error)?
        .ok_or_else(|| ApiError::not_found(format!("record `{entity}` `{id}` was not found")))?;
    if let Some(authorized) = &authorization
        && authorized.condition.is_some()
        && !evaluate_record_policy(
            &runtime.model(),
            authorized,
            &mut *storage,
            &entity,
            &record,
        )
        .await?
    {
        return Err(ApiError::forbidden(format!(
            "record `{entity}` `{id}` is not accessible by this policy"
        )));
    }
    let page = storage
        .workflow_history(&entity, id, page_request)
        .await
        .map_err(ApiError::from_data_error)?;
    match params.get("format").map(String::as_str).unwrap_or("json") {
        "json" => {
            let items: Vec<Value> = page.items.iter().map(workflow_audit_to_json).collect();
            Ok(Json(json!({
                "items": items,
                "total": page.total,
                "limit": page.limit,
                "offset": page.offset,
            }))
            .into_response())
        }
        "csv" => {
            let csv = workflow_history_csv(&page.items);
            let filename = format!("{entity}-{id}-history.csv");
            Ok((
                [
                    (
                        axum::http::header::CONTENT_TYPE,
                        "text/csv; charset=utf-8".to_string(),
                    ),
                    (
                        axum::http::header::CONTENT_DISPOSITION,
                        format!("attachment; filename=\"{filename}\""),
                    ),
                ],
                csv,
            )
                .into_response())
        }
        other => Err(ApiError::invalid_query(format!(
            "unsupported history format `{other}`; expected json or csv"
        ))),
    }
}

fn csv_field(value: &str) -> String {
    if value.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn workflow_history_csv(items: &[WorkflowAuditEntry]) -> String {
    let mut output = String::from("id,entity,record_id,from,to,actor_id,actor_role,occurred_at\n");
    for entry in items {
        let fields = [
            entry.id.to_string(),
            csv_field(&entry.entity),
            entry.record_id.to_string(),
            csv_field(&entry.from_state),
            csv_field(&entry.to_state),
            entry.actor_id.map(|id| id.to_string()).unwrap_or_default(),
            csv_field(entry.actor_role.as_deref().unwrap_or("")),
            csv_field(&entry.occurred_at),
        ];
        output.push_str(&fields.join(","));
        output.push('\n');
    }
    output
}

fn workflow_audit_to_json(entry: &WorkflowAuditEntry) -> Value {
    json!({
        "id": entry.id,
        "entity": entry.entity,
        "record_id": entry.record_id.to_string(),
        "from": entry.from_state,
        "to": entry.to_state,
        "actor_id": entry.actor_id.map(|id| id.to_string()),
        "actor_role": entry.actor_role,
        "occurred_at": entry.occurred_at,
    })
}

async fn list_entity(
    State(runtime): State<Runtime>,
    Path(entity): Path<String>,
    headers: HeaderMap,
    AxumQuery(params): AxumQuery<HashMap<String, String>>,
) -> Result<Response, ApiError> {
    let entity_model = entity_model(&runtime, &entity)?;
    let page = parse_page_params(&params)?;
    let query = Query::new(page);
    execute_query(&runtime, &entity, &entity_model, &query, &headers, "list").await
}

async fn query_entity(
    State(runtime): State<Runtime>,
    Path(entity): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    let entity_model = entity_model(&runtime, &entity)?;
    let body = parse_json_body(&body, true)?;
    let query = parse_query_body(&entity_model, &body)?;
    execute_query(&runtime, &entity, &entity_model, &query, &headers, "query").await
}

async fn execute_query(
    runtime: &Runtime,
    entity: &str,
    entity_model: &EntityModel,
    query: &Query,
    headers: &HeaderMap,
    operation: &str,
) -> Result<Response, ApiError> {
    let mut lease = runtime.storage_lease().await;
    let storage = lease.as_port();
    let authorization = authorize(
        runtime,
        &mut *storage,
        headers,
        entity,
        PermissionAction::Read,
    )
    .await?;
    check_query_fields(authorization.as_ref(), query)?;
    let allowed_fields = authorization
        .as_ref()
        .and_then(Authorization::allowed_fields)
        .map(<[String]>::to_vec);
    let mut storage_query = match authorization
        .as_ref()
        .and_then(|authorized| {
            authorized
                .policy
                .as_ref()
                .map(|policy| (authorized, policy))
        })
        .and_then(|(authorized, policy)| {
            policy
                .condition
                .as_ref()
                .map(|condition| (authorized, condition))
        }) {
        Some((authorized, condition)) => {
            let actor = authorized.actor.as_ref();
            query.clone().with_policy(QueryPolicy {
                expression: condition.clone(),
                actor_id: actor.map(|actor| actor.id),
                actor_role: actor.map(|actor| actor.role.clone()),
            })
        }
        None => query.clone(),
    };
    if let Some(projection) =
        query_projection(runtime, entity, entity_model, allowed_fields.as_deref())
    {
        storage_query = storage_query.with_projection(projection);
    }
    let page_result = storage
        .query(entity, &storage_query)
        .await
        .map_err(ApiError::from_data_error);
    runtime
        .inner
        .metrics
        .record_entity_operation(operation, page_result.is_ok());
    let page = page_result?;
    let mut items = Vec::with_capacity(page.items.len());
    for record in &page.items {
        let evaluated = evaluate_record(
            &mut *storage,
            &runtime.model(),
            runtime.computed_runtimes().as_ref(),
            entity,
            record,
        )
        .await?;
        items.push(record_to_json_filtered(
            record,
            entity_model,
            &evaluated.computed,
            allowed_fields.as_deref(),
        ));
    }
    Ok(Json(json!({
        "items": items,
        "total": page.total,
        "limit": page.limit,
        "offset": page.offset,
    }))
    .into_response())
}
