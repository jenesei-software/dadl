use crate::access::{Actor, authorize};
use crate::computed::evaluate_record;
use crate::error::ApiError;
use crate::json::{parse_fields, parse_query_body, record_to_json};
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
use dadl_data::{DataError, NewRecord, PageRequest, Query, Record, RecordPatch, StoragePort};
use dadl_model::{ApplicationModel, EntityModel, PermissionAction};
use serde_json::{Value, json};
use std::collections::HashMap;
use uuid::Uuid;

pub fn router(runtime: Runtime) -> Router {
    let mut router = Router::new()
        .route("/health", get(health))
        .route("/api/model", get(model))
        .route(
            "/api/entities/{entity}",
            get(list_entity).post(create_entity),
        )
        .route("/api/entities/{entity}/query", post(query_entity))
        .route(
            "/api/entities/{entity}/{id}",
            get(read_entity).patch(update_entity).delete(delete_entity),
        );
    if runtime.inner.security.dev_endpoints {
        router = router
            .route("/api/dev/templates", get(crate::dev::templates))
            .route("/api/dev/check", post(crate::dev::check))
            .route("/api/dev/graph", post(crate::dev::graph))
            .route("/api/dev/eval", post(crate::dev::eval));
    } else {
        router = router
            .route("/api/dev", any(crate::dev::disabled))
            .route("/api/dev/{*path}", any(crate::dev::disabled));
    }
    let router = router.with_state(runtime.clone());
    let router = router.layer(middleware::from_fn_with_state(
        runtime.clone(),
        crate::security::rate_limit_middleware,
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

async fn model(State(runtime): State<Runtime>) -> Json<ApplicationModel> {
    Json(runtime.model().clone())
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
    actor: Option<&Actor>,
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
        apply_update_workflow(model, entity, &current, &mut patch, actor)?;
        storage
            .update(entity, id, version, patch)
            .await
            .map_err(ApiError::from_data_error)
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
    entity: &str,
    id: Uuid,
    version: i64,
) -> Result<(), ApiError> {
    storage
        .begin_transaction()
        .await
        .map_err(ApiError::from_data_error)?;
    match storage.delete(entity, id, version).await {
        Ok(()) => {
            storage
                .commit_transaction()
                .await
                .map_err(ApiError::from_data_error)?;
            Ok(())
        }
        Err(error) => {
            let _ = storage.rollback_transaction().await;
            Err(ApiError::from_data_error(error))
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
    let mut guard = runtime.inner.storage.lock().await;
    let _ = authorize(
        &runtime,
        &mut **guard,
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
    apply_create_workflow(runtime.model(), &entity, &mut fields)?;
    let extra = body.get("extra").cloned().unwrap_or_else(|| json!({}));
    let new_record = NewRecord::new(fields).with_extra(extra);
    let record = insert_transaction(&mut **guard, &entity, new_record).await?;
    let evaluated = evaluate_record(
        &mut **guard,
        runtime.model(),
        &runtime.inner.computed,
        &entity,
        &record,
    )
    .await?;
    Ok((
        StatusCode::CREATED,
        Json(record_to_json(&record, &evaluated.computed)),
    )
        .into_response())
}

async fn read_entity(
    State(runtime): State<Runtime>,
    Path((entity, id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let _ = entity_model(&runtime, &entity)?;
    let id = parse_id(&id)?;
    let mut guard = runtime.inner.storage.lock().await;
    let _ = authorize(
        &runtime,
        &mut **guard,
        &headers,
        &entity,
        PermissionAction::Read,
    )
    .await?;
    let record = guard
        .get(&entity, id)
        .await
        .map_err(ApiError::from_data_error)?
        .ok_or_else(|| ApiError::not_found(format!("record `{entity}` `{id}` was not found")))?;
    let evaluated = evaluate_record(
        &mut **guard,
        runtime.model(),
        &runtime.inner.computed,
        &entity,
        &record,
    )
    .await?;
    Ok(Json(record_to_json(&record, &evaluated.computed)).into_response())
}

async fn update_entity(
    State(runtime): State<Runtime>,
    Path((entity, id)): Path<(String, String)>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiError> {
    let entity_model = entity_model(&runtime, &entity)?;
    let id = parse_id(&id)?;
    let mut guard = runtime.inner.storage.lock().await;
    let actor = authorize(
        &runtime,
        &mut **guard,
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
    let mut patch = RecordPatch::new(fields);
    if let Some(extra) = object.get("extra") {
        patch = patch.with_extra(extra.clone());
    }
    let record = update_transaction(
        &mut **guard,
        runtime.model(),
        actor.as_ref(),
        &entity,
        id,
        version,
        patch,
    )
    .await?;
    let evaluated = evaluate_record(
        &mut **guard,
        runtime.model(),
        &runtime.inner.computed,
        &entity,
        &record,
    )
    .await?;
    Ok(Json(record_to_json(&record, &evaluated.computed)).into_response())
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
    let mut guard = runtime.inner.storage.lock().await;
    let _ = authorize(
        &runtime,
        &mut **guard,
        &headers,
        &entity,
        PermissionAction::Delete,
    )
    .await?;
    delete_transaction(&mut **guard, &entity, id, version).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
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
    execute_query(&runtime, &entity, &entity_model, &query, &headers).await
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
    execute_query(&runtime, &entity, &entity_model, &query, &headers).await
}

async fn execute_query(
    runtime: &Runtime,
    entity: &str,
    _entity_model: &EntityModel,
    query: &Query,
    headers: &HeaderMap,
) -> Result<Response, ApiError> {
    let mut guard = runtime.inner.storage.lock().await;
    let _ = authorize(
        runtime,
        &mut **guard,
        headers,
        entity,
        PermissionAction::Read,
    )
    .await?;
    let page = guard
        .query(entity, query)
        .await
        .map_err(ApiError::from_data_error)?;
    let mut items = Vec::with_capacity(page.items.len());
    for record in &page.items {
        let evaluated = evaluate_record(
            &mut **guard,
            runtime.model(),
            &runtime.inner.computed,
            entity,
            record,
        )
        .await?;
        items.push(record_to_json(record, &evaluated.computed));
    }
    Ok(Json(json!({
        "items": items,
        "total": page.total,
        "limit": page.limit,
        "offset": page.offset,
    }))
    .into_response())
}
