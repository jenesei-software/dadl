use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use dadl_data::{
    ApplyOptions, DataError, DataValue, InMemoryStorage, MigrationRecord, NewRecord, Record,
    RecordId, RecordPatch, SchemaPlan, SchemaPlanner, SchemaState, StorageCapabilities,
    StoragePort,
};
use dadl_parser::DocumentFormat;
use dadl_runtime::{
    Runtime, RuntimeError, RuntimeOptions, SecurityOptions, issue_actor_token, load_model,
    load_model_str,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower::ServiceExt;
use uuid::Uuid;

#[derive(Clone)]
struct SharedStorage {
    inner: Arc<Mutex<InMemoryStorage>>,
}

impl SharedStorage {
    fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(InMemoryStorage::new())),
        }
    }
}

#[async_trait]
impl StoragePort for SharedStorage {
    fn capabilities(&self) -> StorageCapabilities {
        InMemoryStorage::new().capabilities()
    }

    async fn schema_state(&self) -> Result<SchemaState, DataError> {
        self.inner.lock().await.schema_state().await
    }

    async fn apply_schema_plan(
        &mut self,
        plan: SchemaPlan,
        options: ApplyOptions,
    ) -> Result<MigrationRecord, DataError> {
        self.inner
            .lock()
            .await
            .apply_schema_plan(plan, options)
            .await
    }

    async fn begin_transaction(&mut self) -> Result<(), DataError> {
        self.inner.lock().await.begin_transaction().await
    }

    async fn commit_transaction(&mut self) -> Result<(), DataError> {
        self.inner.lock().await.commit_transaction().await
    }

    async fn rollback_transaction(&mut self) -> Result<(), DataError> {
        self.inner.lock().await.rollback_transaction().await
    }

    async fn insert(&mut self, entity: &str, record: NewRecord) -> Result<Record, DataError> {
        self.inner.lock().await.insert(entity, record).await
    }

    async fn get(&mut self, entity: &str, id: RecordId) -> Result<Option<Record>, DataError> {
        self.inner.lock().await.get(entity, id).await
    }

    async fn update(
        &mut self,
        entity: &str,
        id: RecordId,
        expected_version: i64,
        patch: RecordPatch,
    ) -> Result<Record, DataError> {
        self.inner
            .lock()
            .await
            .update(entity, id, expected_version, patch)
            .await
    }

    async fn delete(
        &mut self,
        entity: &str,
        id: RecordId,
        expected_version: i64,
    ) -> Result<(), DataError> {
        self.inner
            .lock()
            .await
            .delete(entity, id, expected_version)
            .await
    }

    async fn query(
        &mut self,
        entity: &str,
        query: &dadl_data::Query,
    ) -> Result<dadl_data::Page<Record>, DataError> {
        self.inner.lock().await.query(entity, query).await
    }

    async fn append_workflow_audit(
        &mut self,
        entry: dadl_data::NewWorkflowAuditEntry,
    ) -> Result<dadl_data::WorkflowAuditEntry, DataError> {
        self.inner.lock().await.append_workflow_audit(entry).await
    }

    async fn workflow_history(
        &mut self,
        entity: &str,
        record_id: RecordId,
        page: dadl_data::PageRequest,
    ) -> Result<dadl_data::Page<dadl_data::WorkflowAuditEntry>, DataError> {
        self.inner
            .lock()
            .await
            .workflow_history(entity, record_id, page)
            .await
    }
}

fn issue_tracker_model() -> dadl_model::ApplicationModel {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/issue-tracker/dadl.yaml");
    load_model(&path).expect("load issue tracker model")
}

async fn seeded_issue_tracker_runtime(security: SecurityOptions) -> (Runtime, Uuid) {
    let model = issue_tracker_model();
    let storage = SharedStorage::new();
    let admin_id = {
        let mut inner = storage.inner.lock().await;
        inner
            .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
            .await
            .unwrap();
        inner.begin_transaction().await.unwrap();
        let role = inner
            .insert(
                "role",
                NewRecord::new(BTreeMap::from([(
                    "name".to_string(),
                    DataValue::String("admin".to_string()),
                )])),
            )
            .await
            .unwrap();
        let user = inner
            .insert(
                "user",
                NewRecord::new(BTreeMap::from([
                    ("name".to_string(), DataValue::String("Root".to_string())),
                    (
                        "email".to_string(),
                        DataValue::String("root@example.com".to_string()),
                    ),
                    ("role".to_string(), DataValue::Uuid(role.id)),
                ])),
            )
            .await
            .unwrap();
        inner.commit_transaction().await.unwrap();
        user.id
    };
    let options = RuntimeOptions {
        security,
        ..Default::default()
    };
    let runtime = Runtime::new(Box::new(storage), model, options)
        .await
        .expect("start runtime");
    (runtime, admin_id)
}

async fn minimal_runtime(security: SecurityOptions) -> Runtime {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: security-demo
  name: Security Demo
entities:
  note:
    fields:
      title:
        type: string
        required: true
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).unwrap();
    Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions {
            security,
            ..Default::default()
        },
    )
    .await
    .unwrap()
}

async fn send(
    app: &Router,
    method: Method,
    uri: &str,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> (StatusCode, HeaderMap, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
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
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, headers, body)
}

#[tokio::test]
async fn bearer_token_auth_success_and_rejections() {
    let (runtime, admin_id) = seeded_issue_tracker_runtime(SecurityOptions {
        token_secret: Some("top-secret".to_string()),
        ..Default::default()
    })
    .await;
    let app = runtime.router();
    let token = issue_actor_token("top-secret", admin_id, Some(60)).unwrap();
    let authorization = format!("Bearer {token}");

    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/entities/issue",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["total"], 0);

    let (status, _, body) = send(&app, Method::GET, "/api/entities/issue", &[], None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "UNAUTHENTICATED");

    let actor_header = admin_id.to_string();
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/entities/issue",
        &[("x-dadl-actor", &actor_header)],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "UNAUTHENTICATED");

    let (status, _, _) = send(
        &app,
        Method::POST,
        "/api/entities/issue",
        &[],
        Some(json!({"fields": {"title": "unauthorized"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let wrong_secret = issue_actor_token("wrong-secret", admin_id, Some(60)).unwrap();
    let wrong_header = format!("Bearer {wrong_secret}");
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/entities/issue",
        &[("authorization", &wrong_header)],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let tampered = format!("Bearer {token}x");
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/entities/issue",
        &[("authorization", &tampered)],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let expired = issue_actor_token("top-secret", admin_id, Some(0)).unwrap();
    let expired_header = format!("Bearer {expired}");
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/entities/issue",
        &[("authorization", &expired_header)],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("expired")
    );

    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/entities/issue",
        &[("authorization", "Basic abc")],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, _) = send(&app, Method::GET, "/health", &[], None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(&app, Method::GET, "/api/model", &[], None).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn token_auth_requires_token_even_without_permissions() {
    let runtime = minimal_runtime(SecurityOptions {
        token_secret: Some("secret".to_string()),
        ..Default::default()
    })
    .await;
    let app = runtime.router();
    let token = issue_actor_token("secret", Uuid::new_v4(), Some(60)).unwrap();
    let authorization = format!("Bearer {token}");

    let (status, _, _) = send(&app, Method::GET, "/api/entities/note", &[], None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/entities/note",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["total"], 0);
}

#[tokio::test]
async fn dev_endpoints_disabled_by_default() {
    let runtime = minimal_runtime(SecurityOptions::default()).await;
    let app = runtime.router();
    let (status, _, body) = send(&app, Method::GET, "/api/dev/templates", &[], None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
    let (status, _, body) = send(
        &app,
        Method::POST,
        "/api/dev/check",
        &[],
        Some(json!({"source": "version: 1"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "NOT_FOUND");
}

#[tokio::test]
async fn cors_allowlist_and_preflight() {
    let runtime = minimal_runtime(SecurityOptions {
        cors_origins: vec!["http://allowed.test".to_string()],
        ..Default::default()
    })
    .await;
    let app = runtime.router();

    let (status, headers, _) = send(
        &app,
        Method::GET,
        "/api/model",
        &[("origin", "http://allowed.test")],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers
            .get("access-control-allow-origin")
            .unwrap()
            .to_str()
            .unwrap(),
        "http://allowed.test"
    );

    let (status, headers, _) = send(
        &app,
        Method::GET,
        "/api/model",
        &[("origin", "http://evil.test")],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!headers.contains_key("access-control-allow-origin"));

    let (status, headers, _) = send(
        &app,
        Method::OPTIONS,
        "/api/entities/note",
        &[
            ("origin", "http://allowed.test"),
            ("access-control-request-method", "POST"),
            ("access-control-request-headers", "content-type"),
        ],
        None,
    )
    .await;
    assert!(status.is_success(), "preflight status {status}");
    assert_eq!(
        headers
            .get("access-control-allow-origin")
            .unwrap()
            .to_str()
            .unwrap(),
        "http://allowed.test"
    );
    assert!(headers.contains_key("access-control-allow-methods"));

    let invalid_model = load_model_str(
        r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: invalid-cors
  name: Invalid CORS
entities:
  note:
    fields:
      title:
        type: string
"#,
        DocumentFormat::Yaml,
    )
    .unwrap();
    let result = Runtime::new(
        Box::new(InMemoryStorage::new()),
        invalid_model,
        RuntimeOptions {
            security: SecurityOptions {
                cors_origins: vec!["http://bad origin".to_string()],
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(result, Err(RuntimeError::Config(_))));
}

async fn get_text(app: &Router, uri: &str) -> (StatusCode, String, String) {
    let response = app
        .clone()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("")
        .to_string();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (
        status,
        content_type,
        String::from_utf8(bytes.to_vec()).unwrap(),
    )
}

fn metric_value(body: &str, name: &str) -> f64 {
    body.lines()
        .find_map(|line| {
            let mut parts = line.split_whitespace();
            if parts.next() == Some(name) {
                parts.next().and_then(|value| value.parse().ok())
            } else {
                None
            }
        })
        .unwrap_or_else(|| panic!("missing metric {name} in:\n{body}"))
}

#[tokio::test]
async fn metrics_endpoint_reports_request_counters() {
    let runtime = minimal_runtime(SecurityOptions::default()).await;
    let app = runtime.router();
    let (status, _, _) = send(&app, Method::GET, "/health", &[], None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(&app, Method::GET, "/missing-route", &[], None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, content_type, body) = get_text(&app, "/metrics").await;
    assert_eq!(status, StatusCode::OK);
    assert!(content_type.starts_with("text/plain; version=0.0.4"));
    assert_eq!(metric_value(&body, "dadl_http_requests_total"), 2.0);
    assert_eq!(metric_value(&body, "dadl_http_errors_total"), 1.0);
    assert_eq!(
        metric_value(&body, "dadl_http_request_duration_seconds_count"),
        2.0
    );
    assert!(metric_value(&body, "dadl_http_request_duration_seconds_sum") >= 0.0);
    assert_eq!(metric_value(&body, "dadl_rate_limited_requests_total"), 0.0);
    assert!(body.contains("dadl_build_info{runtime_version=\""));
}

#[tokio::test]
async fn dev_endpoints_require_configured_bearer_token() {
    let runtime = minimal_runtime(SecurityOptions {
        dev_endpoints: true,
        dev_token: Some("dev-secret".to_string()),
        ..Default::default()
    })
    .await;
    let app = runtime.router();
    let body = json!({"source": "version: 1\napplication:\n  id: dev-auth\n  name: Dev Auth\n"});
    let (status, _, response) = send(
        &app,
        Method::POST,
        "/api/dev/check",
        &[],
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(response["error"]["code"], "UNAUTHENTICATED");
    let (status, _, _) = send(
        &app,
        Method::POST,
        "/api/dev/check",
        &[("authorization", "Bearer wrong")],
        Some(body.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, response) = send(
        &app,
        Method::POST,
        "/api/dev/check",
        &[("authorization", "Bearer dev-secret")],
        Some(body),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(response["valid"], true);
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/dev/templates",
        &[("authorization", "Bearer dev-secret")],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let model = load_model_str(
        "version: 1\napplication:\n  id: dev-auth-empty\n  name: Dev Auth Empty\n",
        DocumentFormat::Yaml,
    )
    .unwrap();
    let empty_token = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions {
            security: SecurityOptions {
                dev_endpoints: true,
                dev_token: Some(String::new()),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(empty_token, Err(RuntimeError::Config(_))));
}

#[tokio::test]
async fn per_ip_rate_limit_isolates_clients() {
    let runtime = minimal_runtime(SecurityOptions {
        rate_limit_rps: Some(1),
        rate_limit_per_ip: true,
        ..Default::default()
    })
    .await;
    let app = runtime.router();
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/model",
        &[("x-forwarded-for", "203.0.113.1, 10.0.0.1")],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/model",
        &[("x-forwarded-for", "203.0.113.1")],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"]["code"], "RATE_LIMITED");
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/model",
        &[("x-forwarded-for", "203.0.113.2")],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, metrics_body) = get_text(&app, "/metrics").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        metric_value(&metrics_body, "dadl_rate_limited_requests_total"),
        1.0
    );
}

#[tokio::test]
async fn metrics_counts_rate_limited_requests_and_stays_scrapeable() {
    let runtime = minimal_runtime(SecurityOptions {
        rate_limit_rps: Some(1),
        ..Default::default()
    })
    .await;
    let app = runtime.router();
    let (status, _, _) = send(&app, Method::GET, "/health", &[], None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = send(&app, Method::GET, "/api/model", &[], None).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"]["code"], "RATE_LIMITED");

    let (status, content_type, metrics_body) = get_text(&app, "/metrics").await;
    assert_eq!(status, StatusCode::OK);
    assert!(content_type.starts_with("text/plain; version=0.0.4"));
    assert_eq!(metric_value(&metrics_body, "dadl_http_requests_total"), 2.0);
    assert_eq!(metric_value(&metrics_body, "dadl_http_errors_total"), 1.0);
    assert_eq!(
        metric_value(&metrics_body, "dadl_rate_limited_requests_total"),
        1.0
    );
}

#[tokio::test]
async fn rate_limit_returns_structured_429() {
    let runtime = minimal_runtime(SecurityOptions {
        rate_limit_rps: Some(1),
        ..Default::default()
    })
    .await;
    let app = runtime.router();
    let (status, _, _) = send(&app, Method::GET, "/api/model", &[], None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = send(&app, Method::GET, "/api/model", &[], None).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(body["error"]["code"], "RATE_LIMITED");
    assert!(body["error"]["message"].is_string());
}
