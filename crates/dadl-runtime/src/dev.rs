use crate::error::ApiError;
use axum::Json;
use axum::body::Bytes;
use dadl_analyzer::check_document;
use dadl_devtools::{TEMPLATES, dependency_graph, evaluate_expression, inspect_model};
use dadl_parser::DocumentFormat;
use serde_json::{Map, Value, json};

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
