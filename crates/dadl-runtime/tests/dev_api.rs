use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use dadl_data::InMemoryStorage;
use dadl_runtime::{Runtime, RuntimeOptions, SecurityOptions, load_model};
use serde_json::{Value, json};
use std::path::Path;
use tower::ServiceExt;

const DEV_SOURCE: &str = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: dev-demo
  name: Dev Demo
entities:
  order:
    fields:
      price:
        type: decimal
        required: true
      quantity:
        type: integer
        required: true
      subtotal:
        type: decimal
        computed: "price * quantity"
      doubled:
        type: decimal
        computed: "subtotal * 2"
"#;

fn issue_tracker_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/issue-tracker/dadl.yaml")
}

async fn runtime_router() -> Router {
    let model = load_model(&issue_tracker_path()).expect("load issue tracker model");
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions {
            security: SecurityOptions {
                dev_endpoints: true,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
    .expect("start runtime");
    runtime.router()
}

async fn send(app: &Router, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    let body = match body {
        Some(value) => {
            builder = builder.header("content-type", "application/json");
            Body::from(value.to_string())
        }
        None => Body::empty(),
    };
    let response = app
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, body)
}

#[tokio::test]
async fn dev_check_and_templates_endpoints() {
    let app = runtime_router().await;

    let (status, valid) = send(
        &app,
        Method::POST,
        "/api/dev/check",
        Some(json!({"source": DEV_SOURCE})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(valid["valid"], true);
    assert_eq!(valid["diagnostics"], json!([]));
    assert_eq!(valid["model"]["application"]["id"], "dev-demo");
    assert_eq!(valid["inspect"]["computed_field_count"], 2);
    assert_eq!(valid["inspect"]["entities"][0]["name"], "order");

    let (status, invalid) = send(
        &app,
        Method::POST,
        "/api/dev/check",
        Some(json!({"source": "version: 2\nplugins:\n  - \"@dadl/preset-app\"\napplication:\n  id: x\n  name: X\nentities:\n  a:\n    fields:\n      t:\n        type: string\n"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(invalid["valid"], false);
    assert_eq!(invalid["model"], Value::Null);
    assert_eq!(invalid["inspect"], Value::Null);
    assert_eq!(invalid["diagnostics"][0]["code"], "DADL_INVALID_VALUE");
    assert_eq!(invalid["diagnostics"][0]["path"], "version");

    let (status, templates) = send(&app, Method::GET, "/api/dev/templates", None).await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = templates["templates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|template| template["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"blank"));
    assert!(names.contains(&"issue-tracker"));
    assert!(templates["templates"][0]["description"].is_string());
    assert!(
        !templates["templates"][0]["source"]
            .as_str()
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn dev_graph_and_eval_endpoints() {
    let app = runtime_router().await;

    let (status, graph) = send(
        &app,
        Method::POST,
        "/api/dev/graph",
        Some(json!({"source": DEV_SOURCE, "format": "yaml"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(graph["valid"], true);
    let entity = &graph["graph"]["entities"][0];
    assert_eq!(entity["entity"], "order");
    assert_eq!(entity["evaluation_order"].as_array().unwrap().len(), 2);
    let doubled = entity["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["field"] == "doubled")
        .unwrap();
    assert_eq!(doubled["dependencies"][0], "subtotal");
    let subtotal = entity["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["field"] == "subtotal")
        .unwrap();
    assert_eq!(subtotal["external_inputs"], json!(["price", "quantity"]));

    let (status, evaluated) = send(
        &app,
        Method::POST,
        "/api/dev/eval",
        Some(json!({
            "source": DEV_SOURCE,
            "entity": "order",
            "expression": "subtotal * 2",
            "context": {"price": "10.5", "quantity": 2},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(evaluated["valid"], true);
    assert_eq!(evaluated["result"]["type"], "decimal");
    assert_eq!(evaluated["result"]["references"][0], "subtotal");
    let value = evaluated["result"]["value"].as_str().unwrap();
    assert_eq!(value.parse::<f64>().unwrap(), 42.0);

    let (status, tool_error) = send(
        &app,
        Method::POST,
        "/api/dev/eval",
        Some(json!({
            "source": DEV_SOURCE,
            "entity": "ghost",
            "expression": "1 + 1",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(tool_error["valid"], false);
    assert_eq!(tool_error["diagnostics"], json!([]));
    assert_eq!(tool_error["result"], Value::Null);
    assert_eq!(tool_error["error"]["code"], "DADL_UNKNOWN_ENTITY");

    let (status, invalid_model_eval) = send(
        &app,
        Method::POST,
        "/api/dev/eval",
        Some(json!({
            "source": "version: 2\nplugins:\n  - \"@dadl/preset-app\"\napplication:\n  id: x\n  name: X\nentities:\n  a:\n    fields:\n      t:\n        type: string\n",
            "entity": "a",
            "expression": "t",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(invalid_model_eval["valid"], false);
    assert_eq!(invalid_model_eval["result"], Value::Null);
    assert_eq!(invalid_model_eval["error"], Value::Null);
    assert_eq!(
        invalid_model_eval["diagnostics"][0]["code"],
        "DADL_INVALID_VALUE"
    );
}

#[tokio::test]
async fn dev_endpoint_request_errors() {
    let app = runtime_router().await;

    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/api/dev/check")
                .header("content-type", "application/json")
                .body(Body::from("{bad"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["error"]["code"], "INVALID_JSON");

    let (status, missing_source) = send(
        &app,
        Method::POST,
        "/api/dev/check",
        Some(json!({"format": "yaml"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(missing_source["error"]["code"], "INVALID_BODY");

    let (status, bad_format) = send(
        &app,
        Method::POST,
        "/api/dev/check",
        Some(json!({"source": DEV_SOURCE, "format": "toml"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_format["error"]["code"], "INVALID_FORMAT");

    let (status, missing_entity) = send(
        &app,
        Method::POST,
        "/api/dev/eval",
        Some(json!({"source": DEV_SOURCE, "expression": "1 + 1"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(missing_entity["error"]["code"], "INVALID_BODY");

    let (status, bad_context) = send(
        &app,
        Method::POST,
        "/api/dev/eval",
        Some(json!({
            "source": DEV_SOURCE,
            "entity": "order",
            "expression": "1 + 1",
            "context": ["not", "object"],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_context["error"]["code"], "INVALID_BODY");
}

const MIGRATION_BASE: &str = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: migration-demo
  name: Migration Demo
entities:
  note:
    fields:
      title:
        type: string
"#;

const MIGRATION_WITH_STATUS: &str = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: migration-demo
  name: Migration Demo
entities:
  note:
    fields:
      title:
        type: string
      status:
        type: string
        required: true
"#;

const MIGRATION_TWO_FIELDS: &str = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: migration-demo
  name: Migration Demo
entities:
  note:
    fields:
      title:
        type: string
      detail:
        type: string
"#;

async fn runtime_with_source(source: &str) -> dadl_runtime::Runtime {
    let model = dadl_runtime::load_model_str(source, dadl_parser::DocumentFormat::Yaml)
        .expect("load migration model");
    dadl_runtime::Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions {
            security: SecurityOptions {
                dev_endpoints: true,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
    .expect("start migration runtime")
}

async fn migration_runtime() -> dadl_runtime::Runtime {
    runtime_with_source(MIGRATION_BASE).await
}

#[tokio::test]
async fn dev_migration_preview_apply_backfill_and_noop() {
    let runtime = migration_runtime().await;
    let app = runtime.router();

    let (status, preview) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/preview",
        Some(json!({
            "source": MIGRATION_BASE,
            "backfills": {"note.status": "active"},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(preview["valid"], true);
    assert_eq!(preview["up_to_date"], true);
    assert_eq!(preview["active_version"], 1);
    assert_eq!(preview["migrations"], 1);
    assert_eq!(preview["plan"], Value::Null);

    let (status, preview) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/preview",
        Some(json!({
            "source": MIGRATION_WITH_STATUS,
            "backfills": {"note.status": "active"},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(preview["valid"], true);
    assert_eq!(preview["up_to_date"], false);
    assert_eq!(preview["plan"]["from_version"], 1);
    assert_eq!(preview["plan"]["to_version"], 2);
    assert_eq!(preview["plan"]["changes"][0]["class"], "backfill");
    assert_eq!(preview["plan"]["changes"][0]["kind"], "add_field");
    assert_eq!(preview["plan"]["changes"][0]["entity"], "note");
    assert_eq!(preview["plan"]["changes"][0]["field"], "status");
    assert!(
        preview["plan"]["changes"][0]["transformation"]
            .as_str()
            .unwrap()
            .starts_with("fill_with:")
    );
    assert!(
        !runtime.model().entities["note"]
            .fields
            .contains_key("status")
    );

    let (status, applied) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/apply",
        Some(json!({
            "source": MIGRATION_WITH_STATUS,
            "backfills": {"note.status": "active"},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(applied["valid"], true);
    assert_eq!(applied["up_to_date"], false);
    assert_eq!(applied["applied"], true);
    assert_eq!(applied["active_version"], 2);
    assert_eq!(applied["migrations"], 2);
    assert_eq!(applied["plan"]["plan_hash"], preview["plan"]["plan_hash"]);
    assert_eq!(applied["migration"]["status"], "applied");
    assert_eq!(applied["migration"]["to_version"], 2);
    assert_eq!(runtime.model().version, 2);
    assert!(
        runtime.model().entities["note"]
            .fields
            .contains_key("status")
    );

    let (status, preview_after) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/preview",
        Some(json!({
            "source": MIGRATION_WITH_STATUS,
            "backfills": {"note.status": "active"},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(preview_after["up_to_date"], true);
    assert_eq!(preview_after["active_version"], 2);
    assert_eq!(preview_after["migrations"], 2);

    let (status, noop_apply) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/apply",
        Some(json!({"source": MIGRATION_WITH_STATUS})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(noop_apply["applied"], false);
    assert_eq!(noop_apply["up_to_date"], true);
}

#[tokio::test]
async fn dev_migration_destructive_guard_app_mismatch_and_invalid_requests() {
    let runtime = runtime_with_source(MIGRATION_TWO_FIELDS).await;
    let app = runtime.router();

    let destructive_source = MIGRATION_BASE;
    let (status, blocked) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/apply",
        Some(json!({"source": destructive_source})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(blocked["error"]["code"], "MIGRATION_REQUIRED");
    assert!(
        runtime.model().entities["note"]
            .fields
            .contains_key("detail")
    );

    let (status, allowed) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/apply",
        Some(json!({
            "source": destructive_source,
            "allow_destructive": true,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(allowed["applied"], true);
    assert!(allowed["plan"]["changes"][0]["class"] == "destructive");
    assert!(
        runtime.model().entities["note"]
            .fields
            .contains_key("title")
    );
    assert!(
        !runtime.model().entities["note"]
            .fields
            .contains_key("detail")
    );

    let mismatch = MIGRATION_BASE.replace("id: migration-demo", "id: other-app");
    let (status, mismatch_body) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/preview",
        Some(json!({"source": mismatch})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(mismatch_body["error"]["code"], "MIGRATION_APP_MISMATCH");

    let (status, invalid_model) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/preview",
        Some(json!({
            "source": "version: 2\nplugins:\n  - \"@dadl/preset-app\"\napplication:\n  id: migration-demo\n  name: X\nentities:\n  note:\n    fields:\n      title:\n        type: string\n",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(invalid_model["valid"], false);
    assert_eq!(invalid_model["plan"], Value::Null);
    assert_eq!(
        invalid_model["diagnostics"][0]["code"],
        "DADL_INVALID_VALUE"
    );

    let (status, bad_key) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/preview",
        Some(json!({
            "source": MIGRATION_BASE,
            "backfills": {"bad": "value"},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_key["error"]["code"], "INVALID_BODY");

    let (status, bad_value) = send(
        &app,
        Method::POST,
        "/api/dev/migrate/preview",
        Some(json!({
            "source": MIGRATION_BASE,
            "backfills": {"note.title": ["array"]},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_value["error"]["code"], "INVALID_BODY");
}

const DEV_TOOLS_SOURCE: &str = r#"version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: dev-tools
  name: Dev Tools
entities:
  user:
    fields:
      name:
        type: string
  note:
    fields:
      title:
        type: string
      owner:
        type: reference
        target: user
      summary:
        type: string
        computed: "concat(title, \" by \", coalesce(owner.name, \"?\"))"
      shout:
        type: string
        computed: "upper(summary)"
"#;

#[tokio::test]
async fn dev_complete_and_trace_endpoints() {
    let app = runtime_router().await;
    let lines: Vec<&str> = DEV_TOOLS_SOURCE.lines().collect();
    let owner_line = lines
        .iter()
        .position(|line| line.contains("owner."))
        .expect("owner path line")
        + 1;
    let owner_column = lines[owner_line - 1].find("owner.").expect("owner prefix") + "owner.".len();
    let (status, completion) = send(
        &app,
        Method::POST,
        "/api/dev/complete",
        Some(json!({
            "source": DEV_TOOLS_SOURCE,
            "line": owner_line,
            "column": owner_column,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{completion}");
    assert_eq!(completion["valid"], true);
    let labels: Vec<&str> = completion["completions"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item["label"].as_str())
        .collect();
    assert!(labels.contains(&"owner.name"), "{labels:?}");
    assert_eq!(completion["completions"][0]["kind"], "field");

    let (status, keyword) = send(
        &app,
        Method::POST,
        "/api/dev/complete",
        Some(json!({
            "source": DEV_TOOLS_SOURCE,
            "line": 1,
            "column": 3,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let keyword_labels: Vec<&str> = keyword["completions"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|item| item["label"].as_str())
        .collect();
    assert!(keyword_labels.contains(&"version"), "{keyword_labels:?}");

    let (status, invalid_complete) = send(
        &app,
        Method::POST,
        "/api/dev/complete",
        Some(json!({
            "source": "version: 2\nplugins:\n  - \"@dadl/preset-app\"\napplication:\n  id: x\n  name: X\nentities:\n  a:\n    fields:\n      t:\n        type: string\n",
            "line": 1,
            "column": 1,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(invalid_complete["valid"], false);
    assert!(invalid_complete["completions"].is_array());

    let (status, missing_line) = send(
        &app,
        Method::POST,
        "/api/dev/complete",
        Some(json!({"source": DEV_TOOLS_SOURCE, "line": "one"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(missing_line["error"]["code"], "INVALID_BODY");

    let (status, trace) = send(
        &app,
        Method::POST,
        "/api/dev/trace",
        Some(json!({
            "source": DEV_TOOLS_SOURCE,
            "entity": "note",
            "context": {"title": "Fix", "owner": {"name": "Ada"}},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{trace}");
    assert_eq!(trace["valid"], true);
    let steps = trace["trace"]["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 2);
    assert_eq!(steps[0]["field"], "summary");
    assert_eq!(steps[0]["value"], "Fix by Ada");
    assert_eq!(steps[0]["line"], 19);
    assert!(
        steps[0]["external_inputs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|value| value == "owner.name")
    );
    assert_eq!(steps[1]["field"], "shout");
    assert_eq!(steps[1]["value"], "FIX BY ADA");
    assert_eq!(steps[1]["line"], 22);
    assert_eq!(steps[1]["dependencies"][0], "summary");
    assert_eq!(trace["trace"]["values"]["summary"], "Fix by Ada");
    assert_eq!(trace["error"], Value::Null);

    let (status, step_error) = send(
        &app,
        Method::POST,
        "/api/dev/trace",
        Some(json!({
            "source": DEV_TOOLS_SOURCE,
            "entity": "note",
            "context": {"title": null, "owner": null},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(step_error["valid"], true);
    let steps = step_error["trace"]["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 1);
    assert_eq!(steps[0]["field"], "summary");
    assert_eq!(steps[0]["error"]["code"], "DADL_EVAL_ERROR");
    assert_eq!(step_error["trace"]["error"]["code"], "DADL_EVAL_ERROR");

    let (status, invalid_context) = send(
        &app,
        Method::POST,
        "/api/dev/trace",
        Some(json!({
            "source": DEV_TOOLS_SOURCE,
            "entity": "note",
            "context": {"missing": 1},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(invalid_context["valid"], false);
    assert_eq!(invalid_context["trace"], Value::Null);
    assert_eq!(invalid_context["error"]["code"], "DADL_INVALID_CONTEXT");
}
