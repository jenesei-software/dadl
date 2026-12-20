use crate::computed::build_computed_runtimes;
use crate::error::ApiError;
use crate::runtime::{Runtime, canonical_without_version, required_model_plugins};
use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use dadl_analyzer::check_document;
use dadl_data::{
    ApplyOptions, DataValue, MigrationRecord, MigrationStatus, SchemaPlan, SchemaPlanner,
};
use dadl_devtools::{
    TEMPLATES, TraceReport, complete_model, dependency_graph, evaluate_expression, inspect_model,
    trace_entity,
};
use dadl_parser::DocumentFormat;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

pub(crate) async fn disabled() -> Result<Json<Value>, ApiError> {
    Err(ApiError::not_found("developer endpoints are disabled"))
}

fn parse_json_body(bytes: &Bytes) -> Result<Value, ApiError> {
    if bytes.is_empty() {
        return Err(ApiError::bad_request(
            "INVALID_BODY",
            "request body is required",
        ));
    }
    serde_json::from_slice(bytes).map_err(|error| {
        ApiError::bad_request("INVALID_JSON", format!("invalid JSON body: {error}"))
    })
}

fn request_source(body: &Value) -> Result<(String, DocumentFormat), ApiError> {
    let Some(object) = body.as_object() else {
        return Err(ApiError::bad_request(
            "INVALID_BODY",
            "request body must be a JSON object",
        ));
    };
    let source = object
        .get("source")
        .and_then(Value::as_str)
        .ok_or_else(|| ApiError::bad_request("INVALID_BODY", "`source` must be a string"))?;
    let format_name = match object.get("format") {
        None | Some(Value::Null) => "yaml",
        Some(Value::String(value)) => value.as_str(),
        Some(_) => {
            return Err(ApiError::bad_request(
                "INVALID_BODY",
                "`format` must be a string",
            ));
        }
    };
    let format = match format_name {
        "yaml" | "yml" => DocumentFormat::Yaml,
        "json" => DocumentFormat::Json,
        other => {
            return Err(ApiError::bad_request(
                "INVALID_FORMAT",
                format!("unsupported format `{other}`; expected yaml or json"),
            ));
        }
    };
    Ok((source.to_string(), format))
}

fn required_string(object: &Map<String, Value>, property: &str) -> Result<String, ApiError> {
    object
        .get(property)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| {
            ApiError::bad_request("INVALID_BODY", format!("`{property}` must be a string"))
        })
}

pub(crate) async fn templates() -> Json<Value> {
    let templates: Vec<Value> = TEMPLATES
        .iter()
        .map(|template| {
            json!({
                "name": template.name,
                "description": template.description,
                "source": template.source,
            })
        })
        .collect();
    Json(json!({ "templates": templates }))
}

pub(crate) async fn check(body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = parse_json_body(&body)?;
    let (source, format) = request_source(&body)?;
    let result = check_document(&source, format);
    if result.valid {
        let model = result.model.expect("valid result has a model");
        let inspect = inspect_model(&model);
        Ok(Json(json!({
            "valid": true,
            "diagnostics": result.diagnostics,
            "model": model,
            "inspect": inspect,
        })))
    } else {
        Ok(Json(json!({
            "valid": false,
            "diagnostics": result.diagnostics,
            "model": Value::Null,
            "inspect": Value::Null,
        })))
    }
}

pub(crate) async fn graph(body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = parse_json_body(&body)?;
    let (source, format) = request_source(&body)?;
    let result = check_document(&source, format);
    if !result.valid {
        return Ok(Json(json!({
            "valid": false,
            "diagnostics": result.diagnostics,
            "graph": Value::Null,
        })));
    }
    let model = result.model.expect("valid result has a model");
    match dependency_graph(&model) {
        Ok(report) => Ok(Json(json!({
            "valid": true,
            "diagnostics": [],
            "graph": report,
        }))),
        Err(error) => Ok(Json(json!({
            "valid": false,
            "diagnostics": [],
            "graph": Value::Null,
            "error": error,
        }))),
    }
}

fn parse_backfills(object: &Map<String, Value>) -> Result<BTreeMap<String, DataValue>, ApiError> {
    let Some(value) = object.get("backfills") else {
        return Ok(BTreeMap::new());
    };
    if value.is_null() {
        return Ok(BTreeMap::new());
    }
    let Some(entries) = value.as_object() else {
        return Err(ApiError::bad_request(
            "INVALID_BODY",
            "`backfills` must be a JSON object",
        ));
    };
    let mut backfills = BTreeMap::new();
    for (key, value) in entries {
        let trimmed = key.trim();
        if trimmed.is_empty() || !trimmed.contains('.') {
            return Err(ApiError::bad_request(
                "INVALID_BODY",
                format!("invalid backfill key `{key}`: expected `entity.field`"),
            ));
        }
        let parsed = match value {
            Value::Null => DataValue::Null,
            Value::Bool(boolean) => DataValue::Boolean(*boolean),
            Value::Number(number) => {
                if let Some(integer) = number.as_i64() {
                    DataValue::Integer(integer)
                } else if number.as_f64().is_some_and(f64::is_finite) {
                    DataValue::String(number.to_string())
                } else {
                    return Err(ApiError::bad_request(
                        "INVALID_BODY",
                        format!("invalid backfill number for `{key}`"),
                    ));
                }
            }
            Value::String(text) => DataValue::String(text.clone()),
            _ => {
                return Err(ApiError::bad_request(
                    "INVALID_BODY",
                    format!("backfill value for `{key}` must be a JSON scalar"),
                ));
            }
        };
        backfills.insert(trimmed.to_string(), parsed);
    }
    Ok(backfills)
}

fn parse_allow_destructive(object: &Map<String, Value>) -> Result<bool, ApiError> {
    match object.get("allow_destructive") {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(value)) => Ok(*value),
        Some(_) => Err(ApiError::bad_request(
            "INVALID_BODY",
            "`allow_destructive` must be a boolean",
        )),
    }
}

fn migration_record_json(record: &MigrationRecord) -> Value {
    json!({
        "from_version": record.from_version,
        "to_version": record.to_version,
        "plan_hash": record.plan_hash,
        "status": match record.status {
            MigrationStatus::Applied => "applied",
            MigrationStatus::Failed => "failed",
        },
        "message": record.message,
    })
}

fn plan_response(
    valid: bool,
    diagnostics: Vec<dadl_model::Diagnostic>,
    up_to_date: bool,
    active_version: Option<u32>,
    migrations: Option<usize>,
    plan: Option<&SchemaPlan>,
) -> Json<Value> {
    Json(json!({
        "valid": valid,
        "diagnostics": diagnostics,
        "up_to_date": up_to_date,
        "active_version": active_version,
        "migrations": migrations,
        "plan": plan.map(SchemaPlan::to_json),
    }))
}

fn request_model(
    source: &str,
    format: DocumentFormat,
) -> Result<
    (
        Option<dadl_model::ApplicationModel>,
        Vec<dadl_model::Diagnostic>,
    ),
    ApiError,
> {
    let result = check_document(source, format);
    if result.valid {
        Ok((result.model, result.diagnostics))
    } else {
        Ok((None, result.diagnostics))
    }
}

fn check_app_id(runtime: &Runtime, model: &dadl_model::ApplicationModel) -> Result<(), ApiError> {
    let current = runtime.model();
    if model.application.id != current.application.id {
        return Err(ApiError::bad_request(
            "MIGRATION_APP_MISMATCH",
            format!(
                "model application id `{}` does not match runtime application id `{}`",
                model.application.id, current.application.id
            ),
        ));
    }
    Ok(())
}

pub(crate) async fn migrate_preview(
    State(runtime): State<Runtime>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let body = parse_json_body(&body)?;
    let (source, format) = request_source(&body)?;
    let object = body.as_object().expect("request_source validated object");
    let backfills = parse_backfills(object)?;
    let (model, diagnostics) = request_model(&source, format)?;
    let Some(model) = model else {
        return Ok(plan_response(false, diagnostics, false, None, None, None));
    };
    check_app_id(&runtime, &model)?;
    let storage = runtime.inner.storage.lock().await;
    let state = storage
        .schema_state()
        .await
        .map_err(ApiError::from_data_error)?;
    let active_version = state.active_model.as_ref().map(|model| model.version);
    let migrations = state.migrations.len();
    if state.active_model.as_ref().is_some_and(|active| {
        canonical_without_version(active) == canonical_without_version(&model)
    }) {
        return Ok(plan_response(
            true,
            diagnostics,
            true,
            active_version,
            Some(migrations),
            None,
        ));
    }
    let mut target = model;
    if let Some(active) = &state.active_model {
        target.version = active
            .version
            .checked_add(1)
            .ok_or_else(|| ApiError::bad_request("MIGRATION_ERROR", "model version overflow"))?;
    }
    let plan = SchemaPlanner::plan_with_backfills(state.active_model.as_ref(), &target, &backfills);
    Ok(plan_response(
        true,
        diagnostics,
        false,
        active_version,
        Some(migrations),
        Some(&plan),
    ))
}

pub(crate) async fn migrate_apply(
    State(runtime): State<Runtime>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let body = parse_json_body(&body)?;
    let (source, format) = request_source(&body)?;
    let object = body.as_object().expect("request_source validated object");
    let backfills = parse_backfills(object)?;
    let allow_destructive = parse_allow_destructive(object)?;
    let (model, diagnostics) = request_model(&source, format)?;
    let Some(model) = model else {
        return Ok(Json(json!({
            "valid": false,
            "diagnostics": diagnostics,
            "up_to_date": false,
            "applied": false,
            "active_version": Value::Null,
            "migrations": Value::Null,
            "plan": Value::Null,
            "migration": Value::Null,
        })));
    };
    check_app_id(&runtime, &model)?;
    let mut storage = runtime.inner.storage.lock().await;
    let state = storage
        .schema_state()
        .await
        .map_err(ApiError::from_data_error)?;
    let active_version = state.active_model.as_ref().map(|model| model.version);
    let migrations = state.migrations.len();
    if state.active_model.as_ref().is_some_and(|active| {
        canonical_without_version(active) == canonical_without_version(&model)
    }) {
        return Ok(Json(json!({
            "valid": true,
            "diagnostics": diagnostics,
            "up_to_date": true,
            "applied": false,
            "active_version": active_version,
            "migrations": migrations,
            "plan": Value::Null,
            "migration": Value::Null,
        })));
    }
    let required = required_model_plugins(&model, storage.provider_ids())
        .map_err(|message| ApiError::bad_request("MIGRATION_PLUGIN_ERROR", message))?;
    for plugin_id in required {
        if !model.plugins.iter().any(|enabled| enabled == plugin_id) {
            return Err(ApiError::bad_request(
                "MIGRATION_PLUGIN_MISSING",
                format!("model requires enabled plugin `{plugin_id}`"),
            ));
        }
    }
    let mut target = model;
    if let Some(active) = &state.active_model {
        target.version = active
            .version
            .checked_add(1)
            .ok_or_else(|| ApiError::bad_request("MIGRATION_ERROR", "model version overflow"))?;
    }
    let plan = SchemaPlanner::plan_with_backfills(state.active_model.as_ref(), &target, &backfills);
    let plan_json = plan.to_json();
    let record = storage
        .apply_schema_plan(plan, ApplyOptions { allow_destructive })
        .await
        .map_err(ApiError::from_data_error)?;
    let computed = build_computed_runtimes(&target).map_err(ApiError::computed)?;
    *runtime
        .inner
        .model
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = std::sync::Arc::new(target.clone());
    *runtime
        .inner
        .computed
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = std::sync::Arc::new(computed);
    Ok(Json(json!({
        "valid": true,
        "diagnostics": diagnostics,
        "up_to_date": false,
        "applied": true,
        "active_version": record.to_version,
        "migrations": migrations + 1,
        "plan": plan_json,
        "migration": migration_record_json(&record),
    })))
}

fn optional_position(
    object: &Map<String, Value>,
    field: &str,
    default: u64,
) -> Result<u64, ApiError> {
    match object.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(Value::Number(number)) => number.as_u64().ok_or_else(|| {
            ApiError::bad_request(
                "INVALID_BODY",
                format!("`{field}` must be a non-negative integer"),
            )
        }),
        Some(_) => Err(ApiError::bad_request(
            "INVALID_BODY",
            format!("`{field}` must be a non-negative integer"),
        )),
    }
}

pub(crate) async fn complete(body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = parse_json_body(&body)?;
    let (source, format) = request_source(&body)?;
    let object = body.as_object().expect("request_source validated object");
    let line = optional_position(object, "line", 1)? as usize;
    let column = optional_position(object, "column", 0)? as usize;
    let result = check_document(&source, format);
    let valid = result.valid;
    let diagnostics = result.diagnostics;
    let model = result.model;
    let completions = complete_model(model.as_ref(), &source, line, column);
    Ok(Json(json!({
        "valid": valid,
        "diagnostics": diagnostics,
        "completions": completions,
    })))
}

fn find_field_line(source: &str, entity: &str, field: &str) -> Option<u32> {
    let lines: Vec<&str> = source.lines().collect();
    let is_field_line = |line: &str| {
        let trimmed = line.trim();
        trimmed.strip_suffix(':').map(str::trim) == Some(field)
            || trimmed.starts_with(&format!("{field}:"))
    };
    for (index, line) in lines.iter().enumerate() {
        let indent = line
            .chars()
            .take_while(|character| *character == ' ')
            .count();
        let trimmed = line.trim();
        if indent == 2 && trimmed.strip_suffix(':').map(str::trim) == Some(entity) {
            for (offset, candidate) in lines[index + 1..].iter().enumerate() {
                let trimmed = candidate.trim();
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    continue;
                }
                let candidate_indent = candidate
                    .chars()
                    .take_while(|character| *character == ' ')
                    .count();
                if candidate_indent <= 2 {
                    break;
                }
                if is_field_line(candidate) {
                    return Some((index + offset + 2) as u32);
                }
            }
        }
    }
    lines
        .iter()
        .position(|line| is_field_line(line))
        .map(|index| (index + 1) as u32)
}

fn trace_report_json(report: &TraceReport, source: &str, entity: &str) -> Value {
    let mut value = serde_json::to_value(report).unwrap_or(Value::Null);
    if let Some(steps) = value.get_mut("steps").and_then(Value::as_array_mut) {
        for step in steps {
            let Some(field) = step.get("field").and_then(Value::as_str) else {
                continue;
            };
            if let Some(line) = find_field_line(source, entity, field)
                && let Some(object) = step.as_object_mut()
            {
                object.insert("line".to_string(), json!(line));
            }
        }
    }
    value
}

pub(crate) async fn trace(body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = parse_json_body(&body)?;
    let (source, format) = request_source(&body)?;
    let object = body.as_object().expect("request_source validated object");
    let entity = required_string(object, "entity")?;
    let context = match object.get("context") {
        None | Some(Value::Null) => json!({}),
        Some(Value::Object(map)) => Value::Object(map.clone()),
        Some(_) => {
            return Err(ApiError::bad_request(
                "INVALID_BODY",
                "`context` must be a JSON object",
            ));
        }
    };
    let result = check_document(&source, format);
    if !result.valid {
        return Ok(Json(json!({
            "valid": false,
            "diagnostics": result.diagnostics,
            "trace": Value::Null,
            "error": Value::Null,
        })));
    }
    let model = result.model.expect("valid result has a model");
    match trace_entity(&model, &entity, &context) {
        Ok(report) => Ok(Json(json!({
            "valid": true,
            "diagnostics": [],
            "trace": trace_report_json(&report, &source, &entity),
            "error": Value::Null,
        }))),
        Err(error) => Ok(Json(json!({
            "valid": false,
            "diagnostics": [],
            "trace": Value::Null,
            "error": error,
        }))),
    }
}

pub(crate) async fn eval(body: Bytes) -> Result<Json<Value>, ApiError> {
    let body = parse_json_body(&body)?;
    let (source, format) = request_source(&body)?;
    let object = body.as_object().expect("request_source validated object");
    let entity = required_string(object, "entity")?;
    let expression = required_string(object, "expression")?;
    let context = match object.get("context") {
        None | Some(Value::Null) => json!({}),
        Some(Value::Object(map)) => Value::Object(map.clone()),
        Some(_) => {
            return Err(ApiError::bad_request(
                "INVALID_BODY",
                "`context` must be a JSON object",
            ));
        }
    };
    let result = check_document(&source, format);
    if !result.valid {
        return Ok(Json(json!({
            "valid": false,
            "diagnostics": result.diagnostics,
            "result": Value::Null,
            "error": Value::Null,
        })));
    }
    let model = result.model.expect("valid result has a model");
    match evaluate_expression(&model, &entity, &expression, &context) {
        Ok(report) => Ok(Json(json!({
            "valid": true,
            "diagnostics": [],
            "result": report,
            "error": Value::Null,
        }))),
        Err(error) => Ok(Json(json!({
            "valid": false,
            "diagnostics": [],
            "result": Value::Null,
            "error": error,
        }))),
    }
}
