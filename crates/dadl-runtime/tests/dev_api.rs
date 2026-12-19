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
