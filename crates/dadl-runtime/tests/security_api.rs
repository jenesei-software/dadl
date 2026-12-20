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
    Runtime, RuntimeError, RuntimeOptions, SecurityOptions, issue_actor_token, issue_refresh_token,
    load_model, load_model_str,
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

    async fn is_token_revoked(
        &mut self,
        token_hash: &str,
        token_id: Option<&str>,
    ) -> Result<bool, DataError> {
        self.inner
            .lock()
            .await
            .is_token_revoked(token_hash, token_id)
            .await
    }

    async fn revoke_token(
        &mut self,
        token_hash: &str,
        token_id: Option<&str>,
    ) -> Result<(), DataError> {
        self.inner
            .lock()
            .await
            .revoke_token(token_hash, token_id)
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
async fn auth_me_reports_disabled_permissions() {
    let runtime = minimal_runtime(SecurityOptions::default()).await;
    let app = runtime.router();
    let (status, _, body) = send(&app, Method::GET, "/api/auth/me", &[], None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["authenticated"], false);
    assert_eq!(body["actor_id"], Value::Null);
    assert_eq!(body["role"], Value::Null);
    assert_eq!(body["permissions_enabled"], false);
    assert_eq!(body["actions"], json!({}));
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

fn metric_labeled(body: &str, metric: &str) -> f64 {
    body.lines()
        .find_map(|line| {
            line.strip_prefix(metric)
                .and_then(|rest| rest.strip_prefix(' '))
                .and_then(|value| value.trim().parse().ok())
        })
        .unwrap_or_else(|| panic!("missing metric {metric} in:\n{body}"))
}

#[tokio::test]
async fn metrics_endpoint_reports_request_counters() {
    let runtime = minimal_runtime(SecurityOptions::default()).await;
    let app = runtime.router();
    let (status, _, _) = send(&app, Method::GET, "/health", &[], None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(&app, Method::GET, "/missing-route", &[], None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _, created) = send(
        &app,
        Method::POST,
        "/api/entities/note",
        &[],
        Some(json!({"fields": {"title": "One"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let note_id = created["id"].as_str().unwrap().to_string();
    let note_uri = format!("/api/entities/note/{note_id}");
    let (status, _, _) = send(&app, Method::GET, &note_uri, &[], None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(&app, Method::GET, "/api/entities/note", &[], None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(
        &app,
        Method::POST,
        "/api/entities/note/query",
        &[],
        Some(json!({"limit": 10})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(
        &app,
        Method::PATCH,
        &note_uri,
        &[],
        Some(json!({"version": 1, "fields": {"title": "Two"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(
        &app,
        Method::DELETE,
        &format!("{note_uri}?version=2"),
        &[],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/entities/note/00000000-0000-0000-0000-000000000000",
        &[],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, content_type, body) = get_text(&app, "/metrics").await;
    assert_eq!(status, StatusCode::OK);
    assert!(content_type.starts_with("text/plain; version=0.0.4"));
    assert_eq!(metric_value(&body, "dadl_http_requests_total"), 9.0);
    assert_eq!(metric_value(&body, "dadl_http_errors_total"), 2.0);
    assert_eq!(
        metric_value(&body, "dadl_http_request_duration_seconds_count"),
        9.0
    );
    assert!(metric_value(&body, "dadl_http_request_duration_seconds_sum") >= 0.0);
    assert_eq!(metric_value(&body, "dadl_rate_limited_requests_total"), 0.0);
    for operation in ["create", "update", "delete", "list", "query"] {
        assert_eq!(
            metric_labeled(
                &body,
                &format!("dadl_entity_operations_total{{operation=\"{operation}\",result=\"ok\"}}")
            ),
            1.0,
            "{body}"
        );
    }
    assert_eq!(
        metric_labeled(
            &body,
            "dadl_entity_operations_total{operation=\"read\",result=\"ok\"}"
        ),
        1.0
    );
    assert_eq!(
        metric_labeled(
            &body,
            "dadl_entity_operations_total{operation=\"read\",result=\"error\"}"
        ),
        1.0
    );
    assert_eq!(
        metric_labeled(&body, "dadl_storage_pool_connections{state=\"available\"}"),
        0.0
    );
    assert_eq!(
        metric_labeled(&body, "dadl_storage_pool_connections{state=\"max\"}"),
        0.0
    );
    assert_eq!(
        metric_value(&body, "dadl_storage_pool_waiting_requests"),
        0.0
    );
    assert!(body.contains("dadl_build_info{runtime_version=\""));
}

#[tokio::test]
async fn metrics_report_policy_decisions() {
    let (runtime, admin_id) = seeded_issue_tracker_runtime(SecurityOptions::default()).await;
    let app = runtime.router();
    let actor_header = admin_id.to_string();
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/entities/issue",
        &[("x-dadl-actor", &actor_header)],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(&app, Method::GET, "/api/entities/issue", &[], None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, body) = get_text(&app, "/metrics").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        metric_labeled(
            &body,
            "dadl_policy_decisions_total{entity=\"issue\",action=\"read\",result=\"allowed\"}"
        ),
        1.0,
        "{body}"
    );
    assert_eq!(
        metric_labeled(
            &body,
            "dadl_policy_decisions_total{entity=\"issue\",action=\"read\",result=\"denied\"}"
        ),
        1.0,
        "{body}"
    );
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

#[tokio::test]
async fn refresh_rotation_and_revocation() {
    let (runtime, admin_id) = seeded_issue_tracker_runtime(SecurityOptions {
        token_secret: Some("top-secret".to_string()),
        token_ttl_seconds: 120,
        refresh_ttl_seconds: 600,
        ..Default::default()
    })
    .await;
    let app = runtime.router();
    let refresh = issue_refresh_token("top-secret", admin_id, Some(600)).unwrap();

    // Refresh tokens cannot be used directly as access tokens.
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/entities/issue",
        &[("authorization", &format!("Bearer {refresh}"))],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _, refreshed) = send(
        &app,
        Method::POST,
        "/api/auth/refresh",
        &[],
        Some(json!({"refresh_token": refresh})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{refreshed}");
    assert_eq!(refreshed["token_type"], "Bearer");
    assert_eq!(refreshed["expires_in"], 120);
    assert_eq!(refreshed["actor_id"], admin_id.to_string());
    let access = refreshed["access_token"].as_str().unwrap().to_string();
    let rotated = refreshed["refresh_token"].as_str().unwrap().to_string();
    assert_ne!(access, refresh);
    assert_ne!(rotated, refresh);

    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/entities/issue",
        &[("authorization", &format!("Bearer {access}"))],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Consumed refresh token is single-use.
    let (status, _, body) = send(
        &app,
        Method::POST,
        "/api/auth/refresh",
        &[],
        Some(json!({"refresh_token": refresh})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["error"]["code"], "UNAUTHENTICATED");

    // Revoking the access token blocks subsequent requests.
    let (status, _, _) = send(
        &app,
        Method::POST,
        "/api/auth/revoke",
        &[("authorization", &format!("Bearer {access}"))],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/entities/issue",
        &[("authorization", &format!("Bearer {access}"))],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("revoked")
    );

    // Access token cannot be exchanged at refresh endpoint.
    let access_again = issue_actor_token("top-secret", admin_id, Some(60)).unwrap();
    let (status, _, _) = send(
        &app,
        Method::POST,
        "/api/auth/refresh",
        &[],
        Some(json!({"refresh_token": access_again})),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn static_denylist_rejects_matching_token_and_refresh_requires_secret() {
    let actor = Uuid::new_v4();
    let revoked = issue_actor_token("secret", actor, Some(60)).unwrap();
    let runtime = minimal_runtime(SecurityOptions {
        token_secret: Some("secret".to_string()),
        revoked_tokens: vec![revoked.clone()],
        ..Default::default()
    })
    .await;
    let app = runtime.router();
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/entities/note",
        &[("authorization", &format!("Bearer {revoked}"))],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("revoked")
    );

    let runtime = minimal_runtime(SecurityOptions::default()).await;
    let app = runtime.router();
    let (status, _, body) = send(
        &app,
        Method::POST,
        "/api/auth/refresh",
        &[],
        Some(json!({"refresh_token": "anything"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_IMPLEMENTED);
    assert_eq!(body["error"]["code"], "UNSUPPORTED_CAPABILITY");
}

const OIDC_JWKS: &str = r#"{"keys":[{"kty":"RSA","kid":"test-key","n":"rtvIF9bArlKuFvREEuVcq3Ifs2yR8bm7fTsMuCVWA33jHbJgaoa1cnRtPVmHMo0EL5dM5P-bVVRFTKKIL55PFBmyINDDqHljlqVKtqOPsMPf5TAl6roREum3ZXcw-AgEkhQ4DKkGDHYx-367Qgaa7RScDFMjhM4mF0CrTxXNp8imFMwZavGXWBHq3ZMwPPqPshPHJL_iFtXWWR7rkixOhqisvZE8K2ELtZgF4Rg-MbsgVSUG0aOVracaeFbix5ATe3ZkGi8UQ3Jn9cWz683-qVVY06rvLfNkJbou3LXVGtCa1sI0dxX7uFZBc9RpMKlTYdVw5YuNZLiIHLVwVI7Pbw","e":"AQAB"},{"kty":"RSA","kid":"expired-key","n":"yw4B3s1km5PsTOz6gXAzoMJc5vVhME5Gk6EFh6dQi00UBw1_eJh4fJfursfFQ8flhGvw28Nmgw0lhdvoMeFXLFci9mZeT9IAFik1NjcJgsKj6pH_zKtj_HFZHaZWujxG7f2BrrgDxlCO0Q0jmJA1xBXsNDrgCI-Z9YB-2JvxGZXvhGY7-eemkFrWUH9lwsgUGORNYgs4k_aqTo64OV-oRnnPERPWJhBN6e-8Pt9pEXJBne5QARCNhso64x-F0HrGAluKD8BMZtG_exqsePlIFtusM79ph8ijmZIoP51le7eNigTfFf0BrG7_x3zlyiexE75mfhmWF4JduwgYDVUmjQ","e":"AQAB"}]}"#;
const OIDC_VALID_JWT: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6InRlc3Qta2V5In0.eyJzdWIiOiIzMzMzMzMzMy0zMzMzLTMzMzMtMzMzMy0zMzMzMzMzMzMzMzMiLCJpc3MiOiJodHRwczovL2lzc3Vlci50ZXN0IiwiYXVkIjoiZGFkbC1ydW50aW1lIiwiZXhwIjo5OTk5OTk5OTk5LCJpYXQiOjE3MDAwMDAwMDAsImp0aSI6Im9pZGMtanRpLTEifQ.oDAwZF0AR96CJb6n8u6fGxTo0FE3os23lVFI469BdR9SNgX9ohW30xLFz1Woo4e1z9-zgbK7nV-yO5VjHsh-HWZ6-7uTt6l8L2iut881-tT7-Bb0vFtmLBwX1mKMhmMFOjiFPNdUfWs6-KEXsH3S6HAXkvT0MVfC9yo2dy5YcoWzwTFRZ11oU1zH_PKS8DaqXD18d3uDW6sPM2TslVebcjrIQAg-wjkPaSDX78yWrfExpi5_rXTF3l8VjtmCv4yL7EPP6F6RpN74xOdmEPSS2nqcuOT1q6GFuSUe02njnyKAtZ4TrdelznVmaQ2zlaP5B6-NwaEeM7sK-fkdMquV2A";
const OIDC_EXPIRED_JWT: &str = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6ImV4cGlyZWQta2V5In0.eyJzdWIiOiIzMzMzMzMzMy0zMzMzLTMzMzMtMzMzMy0zMzMzMzMzMzMzMzMiLCJpc3MiOiJodHRwczovL2lzc3Vlci50ZXN0IiwiYXVkIjoiZGFkbC1ydW50aW1lIiwiZXhwIjoxLCJpYXQiOjF9.M3j_J7LJNwZl4coCYi3E4F2D9lCtWXVeXB1k9c6FBQwv_yOES7VNdmX7CJi2oME7gkCUlVSkb4odbW9u5q8jEvDftETme5VWiBUgjvf_PxyOj1WrMuK-lYxBgobVlDz5bxAb5TTwvqVkmrNC-JQ2m6kuupaQ2fXsHLFsLGIvG7983al88je_l_sfyKQbjBLfqh9CjE0H6QGPNbfdmBnuBQGEsrtk4t5YJQguL-SIZQrZqGpXbpZOoxlww0EiZII-vWsDXEcXpyBSHHVxge1WCNi5nnrQxQbbXvOz-CDdt4_1L-sKVtkj_KPv5TtT2ArKy7Ovwz212aRsMg7mv-E6Cg";

#[tokio::test]
async fn oidc_jwks_rs256_authorizes_and_rejects() {
    let path = std::env::temp_dir().join(format!("dadl-jwks-{}.json", Uuid::new_v4()));
    std::fs::write(&path, OIDC_JWKS).unwrap();
    let runtime = minimal_runtime(SecurityOptions {
        oidc_jwks_file: Some(path.clone()),
        oidc_issuer: Some("https://issuer.test".to_string()),
        oidc_audience: Some("dadl-runtime".to_string()),
        ..Default::default()
    })
    .await;
    let app = runtime.router();
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/entities/note",
        &[("authorization", &format!("Bearer {OIDC_VALID_JWT}"))],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    for token in [
        OIDC_EXPIRED_JWT.to_string(),
        format!("{OIDC_VALID_JWT}x"),
        issue_actor_token("secret", Uuid::new_v4(), Some(60)).unwrap(),
    ] {
        let (status, _, _) = send(
            &app,
            Method::GET,
            "/api/entities/note",
            &[("authorization", &format!("Bearer {token}"))],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }

    let wrong_issuer = minimal_runtime(SecurityOptions {
        oidc_jwks_file: Some(path.clone()),
        oidc_issuer: Some("https://wrong.test".to_string()),
        ..Default::default()
    })
    .await;
    let (status, _, _) = send(
        &wrong_issuer.router(),
        Method::GET,
        "/api/entities/note",
        &[("authorization", &format!("Bearer {OIDC_VALID_JWT}"))],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let wrong_audience = minimal_runtime(SecurityOptions {
        oidc_jwks_file: Some(path.clone()),
        oidc_audience: Some("wrong".to_string()),
        ..Default::default()
    })
    .await;
    let (status, _, _) = send(
        &wrong_audience.router(),
        Method::GET,
        "/api/entities/note",
        &[("authorization", &format!("Bearer {OIDC_VALID_JWT}"))],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let invalid_path = std::env::temp_dir().join(format!("dadl-jwks-bad-{}.json", Uuid::new_v4()));
    std::fs::write(&invalid_path, "{not-json").unwrap();
    let model = load_model_str(
        "version: 1\napplication:\n  id: oidc-bad\n  name: Oidc Bad\n",
        DocumentFormat::Yaml,
    )
    .unwrap();
    let result = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions {
            security: SecurityOptions {
                oidc_jwks_file: Some(invalid_path.clone()),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(result, Err(RuntimeError::Config(_))));
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_file(invalid_path);
}

#[tokio::test]
async fn oidc_discovery_and_jwks_url_fetch_is_cached() {
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let requests = std::sync::Arc::new(AtomicUsize::new(0));
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let requests_thread = requests.clone();
    let stop_thread = stop.clone();
    std::thread::spawn(move || {
        while !stop_thread.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    requests_thread.fetch_add(1, Ordering::Relaxed);
                    let _ = stream.set_nonblocking(false);
                    let mut buffer = [0u8; 4096];
                    let read = stream.read(&mut buffer).unwrap_or(0);
                    let request = String::from_utf8_lossy(&buffer[..read]);
                    let path = request
                        .lines()
                        .next()
                        .and_then(|line| line.split_whitespace().nth(1))
                        .unwrap_or("/");
                    let body = if path == "/discovery" {
                        format!(
                            r#"{{"issuer":"https://issuer.test","jwks_uri":"http://127.0.0.1:{port}/jwks"}}"#
                        )
                    } else if path == "/jwks" {
                        OIDC_JWKS.to_string()
                    } else {
                        String::new()
                    };
                    let status = if path == "/discovery" || path == "/jwks" {
                        "200 OK"
                    } else {
                        "404 Not Found"
                    };
                    let response = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(response.as_bytes());
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    let runtime = minimal_runtime(SecurityOptions {
        oidc_discovery_url: Some(format!("http://127.0.0.1:{port}/discovery")),
        oidc_issuer: Some("https://issuer.test".to_string()),
        oidc_audience: Some("dadl-runtime".to_string()),
        oidc_jwks_cache_seconds: 60,
        ..Default::default()
    })
    .await;
    let app = runtime.router();
    for _ in 0..2 {
        let (status, _, body) = send(
            &app,
            Method::GET,
            "/api/entities/note",
            &[("authorization", &format!("Bearer {OIDC_VALID_JWT}"))],
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    assert_eq!(requests.load(Ordering::Relaxed), 2);

    // Invalid token triggers one forced discovery+JWKS refresh retry.
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/entities/note",
        &[("authorization", &format!("Bearer {OIDC_VALID_JWT}x"))],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(requests.load(Ordering::Relaxed), 4);
    stop.store(true, Ordering::Relaxed);

    let bad_model = load_model_str(
        "version: 1\napplication:\n  id: oidc-bad-url\n  name: Oidc Bad Url\n",
        DocumentFormat::Yaml,
    )
    .unwrap();
    let result = Runtime::new(
        Box::new(InMemoryStorage::new()),
        bad_model,
        RuntimeOptions {
            security: SecurityOptions {
                oidc_discovery_url: Some("ftp://bad".to_string()),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(result, Err(RuntimeError::Config(_))));
}

#[tokio::test]
async fn durable_revocation_survives_runtime_restart() {
    let model = load_model_str(
        "version: 1\nplugins:\n  - \"@dadl/preset-app\"\napplication:\n  id: revoke-restart\n  name: Revoke Restart\nentities:\n  note:\n    fields:\n      title:\n        type: string\n        required: true\n",
        DocumentFormat::Yaml,
    )
    .unwrap();
    let shared = SharedStorage::new();
    let security = SecurityOptions {
        token_secret: Some("restart-secret".to_string()),
        ..Default::default()
    };
    let runtime = Runtime::new(
        Box::new(shared.clone()),
        model.clone(),
        RuntimeOptions {
            security: security.clone(),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let admin_id = Uuid::new_v4();
    let token = issue_actor_token("restart-secret", admin_id, Some(3600)).unwrap();
    let authorization = format!("Bearer {token}");
    let app = runtime.router();
    let (status, _, _) = send(
        &app,
        Method::GET,
        "/api/entities/note",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = send(
        &app,
        Method::POST,
        "/api/auth/revoke",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    drop(app);
    drop(runtime);

    let restarted = Runtime::new(
        Box::new(shared),
        model,
        RuntimeOptions {
            security,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let app = restarted.router();
    let (status, _, body) = send(
        &app,
        Method::GET,
        "/api/entities/note",
        &[("authorization", &authorization)],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(
        body["error"]["message"]
            .as_str()
            .unwrap()
            .contains("revoked")
    );
}

#[tokio::test]
async fn oidc_login_config_and_code_exchange() {
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicBool, Ordering};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let stop_thread = stop.clone();
    let token_requests = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let token_requests_thread = token_requests.clone();
    std::thread::spawn(move || {
        while !stop_thread.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let mut buffer = [0u8; 8192];
                    let read = stream.read(&mut buffer).unwrap_or(0);
                    let request = String::from_utf8_lossy(&buffer[..read]).to_string();
                    let path = request
                        .lines()
                        .next()
                        .and_then(|line| line.split_whitespace().nth(1))
                        .unwrap_or("/");
                    let (status, body) = if path == "/discovery" {
                        (
                            "200 OK",
                            format!(
                                r#"{{"issuer":"https://issuer.test","jwks_uri":"http://127.0.0.1:{port}/jwks","authorization_endpoint":"http://127.0.0.1:{port}/authorize","token_endpoint":"http://127.0.0.1:{port}/token"}}"#
                            ),
                        )
                    } else if path == "/jwks" {
                        ("200 OK", OIDC_JWKS.to_string())
                    } else if path == "/token" {
                        token_requests_thread.lock().unwrap().push(request.clone());
                        let body = request.split("\r\n\r\n").nth(1).unwrap_or("");
                        let expected_redirect =
                            format!("redirect_uri=http%3A%2F%2F127.0.0.1%3A{port}%2Fcallback");
                        if body.contains("code=good-code")
                            && body.contains("code_verifier=verifier-1")
                            && body.contains("client_secret=secret-1")
                            && body.contains(&expected_redirect)
                        {
                            (
                                "200 OK",
                                r#"{"access_token":"access-1","refresh_token":"refresh-1","token_type":"Bearer","expires_in":3600}"#.to_string(),
                            )
                        } else {
                            (
                                "400 Bad Request",
                                r#"{"error":"invalid_grant","error_description":"bad code"}"#
                                    .to_string(),
                            )
                        }
                    } else {
                        ("404 Not Found", String::new())
                    };
                    let response = format!(
                        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(response.as_bytes());
                }
                Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });

    let security = SecurityOptions {
        oidc_discovery_url: Some(format!("http://127.0.0.1:{port}/discovery")),
        oidc_issuer: Some("https://issuer.test".to_string()),
        oidc_audience: Some("dadl-runtime".to_string()),
        oidc_client_id: Some("client-1".to_string()),
        oidc_client_secret: Some("secret-1".to_string()),
        oidc_redirect_uri: Some(format!("http://127.0.0.1:{port}/callback")),
        oidc_jwks_cache_seconds: 60,
        ..Default::default()
    };
    let runtime = minimal_runtime(security.clone()).await;
    let app = runtime.router();
    let (status, _, config) = send(&app, Method::GET, "/api/auth/oidc/config", &[], None).await;
    assert_eq!(status, StatusCode::OK, "{config}");
    assert_eq!(config["enabled"], true);
    assert_eq!(config["client_id"], "client-1");
    assert_eq!(
        config["authorization_endpoint"],
        format!("http://127.0.0.1:{port}/authorize")
    );
    assert_eq!(config["scopes"], "openid profile email");
    assert!(config.get("client_secret").is_none());
    assert!(config.get("token_endpoint").is_none());

    let redirect_uri = format!("http://127.0.0.1:{port}/callback");
    let (status, _, tokens) = send(
        &app,
        Method::POST,
        "/api/auth/oidc/exchange",
        &[],
        Some(json!({
            "code": "good-code",
            "code_verifier": "verifier-1",
            "redirect_uri": redirect_uri,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{tokens}");
    assert_eq!(tokens["access_token"], "access-1");
    assert_eq!(tokens["refresh_token"], "refresh-1");
    assert_eq!(tokens["token_type"], "Bearer");
    {
        let captured = token_requests.lock().unwrap();
        assert_eq!(captured.len(), 1);
        let request = &captured[0];
        assert!(request.starts_with("POST /token HTTP/1.1"));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("content-type: application/x-www-form-urlencoded")
        );
        assert!(request.contains("grant_type=authorization_code"));
        assert!(request.contains("client_id=client-1"));
        assert!(request.contains("client_secret=secret-1"));
    }

    let (status, _, failed) = send(
        &app,
        Method::POST,
        "/api/auth/oidc/exchange",
        &[],
        Some(json!({
            "code": "bad-code",
            "code_verifier": "verifier-1",
            "redirect_uri": redirect_uri,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(failed["error"]["code"], "OIDC_EXCHANGE_FAILED");
    assert!(
        failed["error"]["message"]
            .as_str()
            .unwrap()
            .contains("invalid_grant")
    );

    let (status, _, mismatch) = send(
        &app,
        Method::POST,
        "/api/auth/oidc/exchange",
        &[],
        Some(json!({
            "code": "good-code",
            "code_verifier": "verifier-1",
            "redirect_uri": "http://127.0.0.1:9999/other",
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert_eq!(mismatch["error"]["code"], "OIDC_EXCHANGE_FAILED");

    let (status, _, missing) = send(
        &app,
        Method::POST,
        "/api/auth/oidc/exchange",
        &[],
        Some(json!({"code": "good-code"})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(missing["error"]["code"], "INVALID_BODY");

    stop.store(true, Ordering::Relaxed);

    let disabled = minimal_runtime(SecurityOptions::default()).await;
    let (status, _, config) = send(
        &disabled.router(),
        Method::GET,
        "/api/auth/oidc/config",
        &[],
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(config["enabled"], false);

    let model = load_model_str(
        "version: 1\nplugins:\n  - \"@dadl/preset-app\"\napplication:\n  id: oidc-login-bad\n  name: Oidc Login Bad\nentities:\n  note:\n    fields:\n      title:\n        type: string\n",
        DocumentFormat::Yaml,
    )
    .unwrap();
    let missing_redirect = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model.clone(),
        RuntimeOptions {
            security: SecurityOptions {
                oidc_discovery_url: Some(format!("http://127.0.0.1:{port}/discovery")),
                oidc_client_id: Some("client-1".to_string()),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(missing_redirect, Err(RuntimeError::Config(_))));
    let missing_token_endpoint = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions {
            security: SecurityOptions {
                oidc_jwks_url: Some(format!("http://127.0.0.1:{port}/jwks")),
                oidc_client_id: Some("client-1".to_string()),
                oidc_redirect_uri: Some("http://127.0.0.1:3000/callback".to_string()),
                oidc_authorization_endpoint: Some(format!("http://127.0.0.1:{port}/authorize")),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await;
    assert!(matches!(
        missing_token_endpoint,
        Err(RuntimeError::Config(_))
    ));
}
