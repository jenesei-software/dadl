use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use dadl_data::{
    ApplyOptions, ConstraintKind, DataError, DataValue, InMemoryStorage, MigrationRecord,
    NewRecord, NewWorkflowAuditEntry, PageRequest, Record, RecordId, RecordPatch, SchemaPlan,
    SchemaPlanner, SchemaState, StorageCapabilities, StoragePort,
};
use dadl_parser::DocumentFormat;
use dadl_runtime::{Runtime, RuntimeError, RuntimeOptions, load_model, load_model_str};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower::ServiceExt;

fn example_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/issue-tracker/dadl.yaml")
}

fn issue_tracker_model() -> dadl_model::ApplicationModel {
    load_model(&example_path()).expect("load issue tracker example")
}

#[test]
fn runtime_load_model_verifies_sibling_lockfile() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let source_model = workspace.join("examples/issue-tracker/dadl.yaml");
    let source_lock = workspace.join("examples/issue-tracker/dadl.lock");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir =
        std::env::temp_dir().join(format!("dadl-runtime-lock-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let model_path = dir.join("dadl.yaml");
    let lock_path = dir.join("dadl.lock");
    std::fs::copy(&source_model, &model_path).unwrap();
    std::fs::copy(&source_lock, &lock_path).unwrap();
    assert!(load_model(&model_path).is_ok());
    let lock = std::fs::read_to_string(&lock_path).unwrap();
    std::fs::write(
        &lock_path,
        lock.replace("\"lock_hash\"", "\"lock_hash_bad\""),
    )
    .unwrap();
    let error = load_model(&model_path).expect_err("bad lockfile rejected");
    assert!(matches!(error, RuntimeError::InvalidModel(_)));
    let _ = std::fs::remove_dir_all(dir);
}

async fn setup_issue_tracker() -> Runtime {
    Runtime::new(
        Box::new(InMemoryStorage::new()),
        issue_tracker_model(),
        RuntimeOptions::default(),
    )
    .await
    .expect("start runtime")
}

async fn call_as(
    app: &Router,
    actor: Option<&str>,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(actor) = actor {
        builder = builder.header("x-dadl-actor", actor);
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
        .oneshot(builder.body(body).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body bytes");
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).expect("JSON response body")
    };
    (status, body)
}

async fn call(app: &Router, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    call_as(app, None, method, uri, body).await
}

async fn call_as_actor(
    app: &Router,
    actor: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call_as(app, Some(actor), method, uri, body).await
}

struct SeededRuntime {
    runtime: Runtime,
    admin_id: String,
    member_id: String,
}

async fn seeded_issue_tracker() -> SeededRuntime {
    let model = issue_tracker_model();
    let storage = SharedStorage::new();
    let (admin_id, member_id) = {
        let mut inner = storage.inner.lock().await;
        inner
            .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
            .await
            .unwrap();
        inner.begin_transaction().await.unwrap();
        let admin_role = inner
            .insert(
                "role",
                NewRecord::new(BTreeMap::from([(
                    "name".to_string(),
                    DataValue::String("admin".to_string()),
                )])),
            )
            .await
            .unwrap();
        let member_role = inner
            .insert(
                "role",
                NewRecord::new(BTreeMap::from([(
                    "name".to_string(),
                    DataValue::String("member".to_string()),
                )])),
            )
            .await
            .unwrap();
        let admin = inner
            .insert(
                "user",
                NewRecord::new(BTreeMap::from([
                    ("name".to_string(), DataValue::String("Alice".to_string())),
                    (
                        "email".to_string(),
                        DataValue::String("alice@example.com".to_string()),
                    ),
                    ("role".to_string(), DataValue::Uuid(admin_role.id)),
                ])),
            )
            .await
            .unwrap();
        let member = inner
            .insert(
                "user",
                NewRecord::new(BTreeMap::from([
                    ("name".to_string(), DataValue::String("Bob".to_string())),
                    (
                        "email".to_string(),
                        DataValue::String("bob@example.com".to_string()),
                    ),
                    ("role".to_string(), DataValue::Uuid(member_role.id)),
                ])),
            )
            .await
            .unwrap();
        inner.commit_transaction().await.unwrap();
        (admin.id.to_string(), member.id.to_string())
    };
    let runtime = Runtime::new(Box::new(storage), model, RuntimeOptions::default())
        .await
        .expect("start seeded runtime");
    SeededRuntime {
        runtime,
        admin_id,
        member_id,
    }
}

#[tokio::test]
async fn health_and_model_endpoints() {
    let runtime = setup_issue_tracker().await;
    let app = runtime.router();

    let (status, body) = call(&app, Method::GET, "/health", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");

    let (status, body) = call(&app, Method::GET, "/api/model", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["application"]["id"], "issue-tracker");
    assert_eq!(
        body["entities"]["issue"]["fields"]["display"]["computed"],
        "concat(title, \" [\", coalesce(status, \"open\"), \"]\")"
    );
    assert_eq!(
        body["entities"]["issue"]["fields"]["assignee_label"]["computed"],
        "coalesce(assignee.name, \"Unassigned\")"
    );
}

#[tokio::test]
async fn issue_tracker_crud_computed_query_lifecycle() {
    let seeded = seeded_issue_tracker().await;
    let app = seeded.runtime.router();
    let admin = seeded.admin_id.as_str();

    let (status, role) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/role",
        Some(json!({"fields": {"name": "developer"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let role_id = role["id"].as_str().expect("role id").to_string();

    let (status, user) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/user",
        Some(json!({
            "fields": {
                "name": "Alice",
                "email": "alice@example.com",
                "role": role_id,
            },
            "extra": {"tag": "vip"},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let user_id = user["id"].as_str().expect("user id").to_string();
    assert_eq!(user["extra"]["tag"], "vip");
    assert_eq!(user["computed"], json!({}));

    let (status, issue) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/issue",
        Some(json!({
            "fields": {"title": "Fix bug", "assignee": user_id},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(issue["version"], 1);
    assert_eq!(issue["fields"]["status"], "open");
    assert_eq!(issue["computed"]["display"], "Fix bug [open]");
    assert_eq!(issue["computed"]["assignee_label"], "Alice");
    let issue_id = issue["id"].as_str().expect("issue id").to_string();

    let (status, lonely) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/issue",
        Some(json!({
            "fields": {"title": "Lonely"},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(lonely["fields"]["status"], "open");
    assert_eq!(lonely["computed"]["display"], "Lonely [open]");
    assert_eq!(lonely["computed"]["assignee_label"], "Unassigned");
    let lonely_id = lonely["id"].as_str().expect("lonely id").to_string();
    let lonely_uri = format!("/api/entities/issue/{lonely_id}");
    let (status, lonely_done) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &lonely_uri,
        Some(json!({"version": 1, "fields": {"status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(lonely_done["version"], 2);
    assert_eq!(lonely_done["fields"]["status"], "done");
    assert_eq!(lonely_done["fields"]["resolution"], "done");
    assert_eq!(lonely_done["computed"]["display"], "Lonely [done]");
    assert_eq!(lonely_done["computed"]["assignee_label"], "Unassigned");

    let read_uri = format!("/api/entities/issue/{issue_id}");
    let (status, read) = call_as_actor(&app, admin, Method::GET, &read_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(read["computed"]["display"], "Fix bug [open]");

    let (status, patched) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &read_uri,
        Some(json!({
            "version": 1,
            "fields": {"title": "Fix bug now", "status": "in_progress"},
            "extra": {"priority": "high"},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patched["version"], 2);
    assert_eq!(patched["extra"]["priority"], "high");
    assert_eq!(patched["fields"]["status"], "in_progress");
    assert_eq!(patched["computed"]["display"], "Fix bug now [in_progress]");
    assert_eq!(patched["computed"]["assignee_label"], "Alice");

    let (status, stale) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &read_uri,
        Some(json!({"version": 1, "fields": {"title": "stale"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(stale["error"]["code"], "CONCURRENCY_CONFLICT");

    let (status, invalid_enum) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &read_uri,
        Some(json!({"version": 2, "fields": {"status": "bogus"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(invalid_enum["error"]["code"], "CHECK_VIOLATION");

    let (status, invalid_transition) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &read_uri,
        Some(json!({"version": 2, "fields": {"status": "open"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(invalid_transition["error"]["code"], "INVALID_TRANSITION");

    let (status, computed_write) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &read_uri,
        Some(json!({"version": 2, "fields": {"display": "nope"}})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(computed_write["error"]["code"], "SCHEMA_CONFLICT");

    let (status, unchanged) = call_as_actor(&app, admin, Method::GET, &read_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(unchanged["version"], 2);
    assert_eq!(unchanged["fields"]["title"], "Fix bug now");
    assert_eq!(unchanged["fields"]["status"], "in_progress");

    let (status, page) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/issue/query",
        Some(json!({
            "filters": [{"field": "status", "op": "eq", "value": "in_progress"}],
            "sort": [{"field": "title", "direction": "asc"}],
            "limit": 10,
            "offset": 0,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["total"], 1);
    assert_eq!(page["items"][0]["id"], issue_id);
    assert_eq!(
        page["items"][0]["computed"]["display"],
        "Fix bug now [in_progress]"
    );

    let (status, nulls) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/issue/query",
        Some(json!({
            "filters": [{"field": "assignee", "op": "isnull", "value": true}],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(nulls["total"], 1);
    assert_eq!(nulls["items"][0]["id"], lonely_id);
    assert_eq!(
        nulls["items"][0]["computed"]["assignee_label"],
        "Unassigned"
    );

    let (status, computed_page) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/issue/query",
        Some(json!({
            "filters": [{"field": "display", "op": "eq", "value": "Lonely [done]"}],
            "sort": [{"field": "display", "direction": "asc"}],
            "limit": 10,
            "offset": 0,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(computed_page["total"], 1);
    assert_eq!(computed_page["items"][0]["id"], lonely_id);

    let (status, in_page) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/issue/query",
        Some(json!({
            "filters": [{"field": "status", "op": "in", "value": ["done"]}],
            "sort": [{"field": "title", "direction": "desc"}],
            "limit": 1,
            "offset": 0,
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(in_page["total"], 1);
    assert_eq!(in_page["limit"], 1);
    assert_eq!(in_page["offset"], 0);
    assert_eq!(in_page["items"].as_array().unwrap().len(), 1);
    assert_eq!(in_page["items"][0]["id"], lonely_id);

    for bad_body in [
        json!({"filters": [{"field": "nope", "op": "eq", "value": "x"}]}),
        json!({"filters": [{"field": "status", "op": "like", "value": "x"}]}),
        json!({"filters": [{"field": "title", "op": "eq", "value": 123}]}),
        json!({"filters": [{"field": "display", "op": "eq", "value": 123}]}),
        json!({"sort": [{"field": "display", "direction": "sideways"}]}),
        json!({"limit": -1}),
        json!({"offset": "zero"}),
    ] {
        let (status, error) = call_as_actor(
            &app,
            admin,
            Method::POST,
            "/api/entities/issue/query",
            Some(bad_body),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(error["error"]["code"], "INVALID_QUERY");
    }

    let (status, list) = call_as_actor(
        &app,
        admin,
        Method::GET,
        "/api/entities/issue?limit=10&offset=0",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(list["total"], 2);
    assert_eq!(list["items"].as_array().unwrap().len(), 2);

    let delete_uri = format!("/api/entities/issue/{lonely_id}");
    let (status, missing_version) =
        call_as_actor(&app, admin, Method::DELETE, &delete_uri, None).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(missing_version["error"]["code"], "INVALID_BODY");

    let (status, _) = call_as_actor(
        &app,
        admin,
        Method::DELETE,
        &format!("{delete_uri}?version=2"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, not_found) = call_as_actor(&app, admin, Method::GET, &delete_uri, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(not_found["error"]["code"], "NOT_FOUND");

    let (status, _) = call_as_actor(
        &app,
        admin,
        Method::DELETE,
        &format!("{read_uri}?version=1"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    let (status, _) = call_as_actor(
        &app,
        admin,
        Method::DELETE,
        &format!("{read_uri}?version=2"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
}

#[tokio::test]
async fn permissions_enforce_issue_tracker_roles() {
    let seeded = seeded_issue_tracker().await;
    let app = seeded.runtime.router();
    let admin = seeded.admin_id.as_str();
    let member = seeded.member_id.as_str();

    for actor in [
        None,
        Some("not-a-uuid"),
        Some("00000000-0000-0000-0000-000000000000"),
    ] {
        let (status, error) = call_as(&app, actor, Method::GET, "/api/entities/issue", None).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(error["error"]["code"], "UNAUTHENTICATED");
    }

    let (status, empty) =
        call_as_actor(&app, member, Method::GET, "/api/entities/issue", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty["total"], 0);

    let (status, issue) = call_as_actor(
        &app,
        member,
        Method::POST,
        "/api/entities/issue",
        Some(json!({"fields": {"title": "Member issue"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let issue_id = issue["id"].as_str().unwrap().to_string();
    let issue_uri = format!("/api/entities/issue/{issue_id}");

    let (status, patched) = call_as_actor(
        &app,
        member,
        Method::PATCH,
        &issue_uri,
        Some(json!({"version": 1, "fields": {"title": "Updated"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patched["version"], 2);

    let (status, denied) = call_as_actor(
        &app,
        member,
        Method::DELETE,
        &format!("{issue_uri}?version=2"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(denied["error"]["code"], "FORBIDDEN");
    let (status, still_there) = call_as_actor(&app, member, Method::GET, &issue_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(still_there["fields"]["title"], "Updated");

    let (status, roles_before) =
        call_as_actor(&app, admin, Method::GET, "/api/entities/role", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(roles_before["total"], 2);
    let (status, denied_role) = call_as_actor(
        &app,
        member,
        Method::POST,
        "/api/entities/role",
        Some(json!({"fields": {"name": "denied"}})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(denied_role["error"]["code"], "FORBIDDEN");
    let (_, roles_after) =
        call_as_actor(&app, admin, Method::GET, "/api/entities/role", None).await;
    assert_eq!(roles_after["total"], 2);

    let (status, queried) = call_as_actor(
        &app,
        member,
        Method::POST,
        "/api/entities/issue/query",
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(queried["total"], 1);

    let (status, _) = call_as_actor(
        &app,
        admin,
        Method::DELETE,
        &format!("{issue_uri}?version=2"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = call_as_actor(&app, member, Method::GET, &issue_uri, None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn permissions_revision_and_wildcard_policy_apply() {
    let model_a_source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: permissions-sync
  name: Permissions Sync
entities:
  role:
    fields:
      name:
        type: string
        required: true
  user:
    fields:
      role:
        type: reference
        target: role
  note:
    fields:
      title:
        type: string
        required: true
  secret:
    fields:
      title:
        type: string
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    note:
      read:
        - "*"
      create:
        - admin
      update:
        - admin
      delete:
        - admin
"#;
    let model_b_source = model_a_source.replace(
        "      create:\n        - admin",
        "      create:\n        - viewer",
    );
    let model_a = load_model_str(model_a_source, DocumentFormat::Yaml).unwrap();
    let model_b = load_model_str(&model_b_source, DocumentFormat::Yaml).unwrap();
    let storage = SharedStorage::new();
    let viewer_id = {
        let mut inner = storage.inner.lock().await;
        inner
            .apply_schema_plan(SchemaPlanner::plan(None, &model_a), ApplyOptions::default())
            .await
            .unwrap();
        inner.begin_transaction().await.unwrap();
        let role = inner
            .insert(
                "role",
                NewRecord::new(BTreeMap::from([(
                    "name".to_string(),
                    DataValue::String("viewer".to_string()),
                )])),
            )
            .await
            .unwrap();
        let user = inner
            .insert(
                "user",
                NewRecord::new(BTreeMap::from([(
                    "role".to_string(),
                    DataValue::Uuid(role.id),
                )])),
            )
            .await
            .unwrap();
        inner.commit_transaction().await.unwrap();
        user.id.to_string()
    };
    let runtime_a = Runtime::new(
        Box::new(storage.clone()),
        model_a,
        RuntimeOptions::default(),
    )
    .await
    .unwrap();
    assert_eq!(runtime_a.schema_state().await.unwrap().migrations.len(), 1);
    let app_a = runtime_a.router();

    let (status, listed) =
        call_as_actor(&app_a, &viewer_id, Method::GET, "/api/entities/note", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["total"], 0);
    let (status, denied) = call_as_actor(
        &app_a,
        &viewer_id,
        Method::POST,
        "/api/entities/note",
        Some(json!({"fields": {"title": "N"}})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(denied["error"]["code"], "FORBIDDEN");
    let (status, missing_policy) = call_as_actor(
        &app_a,
        &viewer_id,
        Method::GET,
        "/api/entities/secret",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(missing_policy["error"]["code"], "FORBIDDEN");

    let runtime_b = Runtime::new(
        Box::new(storage.clone()),
        model_b,
        RuntimeOptions::default(),
    )
    .await
    .unwrap();
    assert_eq!(runtime_b.model().version, 2);
    let state_b = runtime_b.schema_state().await.unwrap();
    assert_eq!(state_b.migrations.len(), 2);
    assert_eq!(state_b.active_model.as_ref().unwrap().version, 2);
    let app_b = runtime_b.router();
    let (status, created) = call_as_actor(
        &app_b,
        &viewer_id,
        Method::POST,
        "/api/entities/note",
        Some(json!({"fields": {"title": "Now allowed"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["fields"]["title"], "Now allowed");
}

#[tokio::test]
async fn open_model_without_permissions_requires_no_actor() {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: open
  name: Open
entities:
  note:
    fields:
      title:
        type: string
        required: true
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).unwrap();
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions::default(),
    )
    .await
    .unwrap();
    let app = runtime.router();
    let (status, _created) = call(
        &app,
        Method::POST,
        "/api/entities/note",
        Some(json!({"fields": {"title": "Open"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let (status, listed) = call(&app, Method::GET, "/api/entities/note", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["total"], 1);
}

#[tokio::test]
async fn workflow_enforcement_and_role_rules() {
    let seeded = seeded_issue_tracker().await;
    let app = seeded.runtime.router();
    let admin = seeded.admin_id.as_str();
    let member = seeded.member_id.as_str();

    let (status, rejected_create) = call_as_actor(
        &app,
        member,
        Method::POST,
        "/api/entities/issue",
        Some(json!({"fields": {"title": "Bad", "status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(rejected_create["error"]["code"], "WORKFLOW_VIOLATION");

    let (status, issue) = call_as_actor(
        &app,
        member,
        Method::POST,
        "/api/entities/issue",
        Some(json!({"fields": {"title": "Flow"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(issue["fields"]["status"], "open");
    assert_eq!(issue["fields"]["resolution"], Value::Null);
    let issue_id = issue["id"].as_str().unwrap().to_string();
    let issue_uri = format!("/api/entities/issue/{issue_id}");

    let (status, denied_transition) = call_as_actor(
        &app,
        member,
        Method::PATCH,
        &issue_uri,
        Some(json!({"version": 1, "fields": {"status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(denied_transition["error"]["code"], "FORBIDDEN");
    let (_, unchanged) = call_as_actor(&app, member, Method::GET, &issue_uri, None).await;
    assert_eq!(unchanged["version"], 1);
    assert_eq!(unchanged["fields"]["status"], "open");

    let (status, in_progress) = call_as_actor(
        &app,
        member,
        Method::PATCH,
        &issue_uri,
        Some(json!({"version": 1, "fields": {"status": "in_progress"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(in_progress["version"], 2);
    assert_eq!(in_progress["fields"]["status"], "in_progress");

    let (status, done) = call_as_actor(
        &app,
        member,
        Method::PATCH,
        &issue_uri,
        Some(json!({"version": 2, "fields": {"status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(done["version"], 3);
    assert_eq!(done["fields"]["status"], "done");
    assert_eq!(done["fields"]["resolution"], "done");

    let (status, invalid_back) = call_as_actor(
        &app,
        member,
        Method::PATCH,
        &issue_uri,
        Some(json!({"version": 3, "fields": {"status": "in_progress"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(invalid_back["error"]["code"], "INVALID_TRANSITION");
    let (_, still_done) = call_as_actor(&app, member, Method::GET, &issue_uri, None).await;
    assert_eq!(still_done["version"], 3);
    assert_eq!(still_done["fields"]["status"], "done");
    assert_eq!(still_done["fields"]["resolution"], "done");

    let (status, admin_issue) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/issue",
        Some(json!({"fields": {"title": "Admin flow", "status": "open"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let admin_issue_id = admin_issue["id"].as_str().unwrap().to_string();
    let (status, admin_done) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &format!("/api/entities/issue/{admin_issue_id}"),
        Some(json!({"version": 1, "fields": {"status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(admin_done["fields"]["resolution"], "done");

    let (status, stale_transition) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &format!("/api/entities/issue/{admin_issue_id}"),
        Some(json!({"version": 1, "fields": {"status": "open"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(stale_transition["error"]["code"], "CONCURRENCY_CONFLICT");
}

#[tokio::test]
async fn workflow_actions_apply_without_permissions() {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: workflow-open
  name: Workflow Open
entities:
  article:
    fields:
      title:
        type: string
        required: true
      state:
        type: enum
        values: [draft, published]
      flag:
        type: boolean
      score:
        type: integer
workflows:
  article:
    field: state
    initial: draft
    transitions:
      - from: draft
        to: published
        set:
          flag: true
          score: 10
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).unwrap();
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions::default(),
    )
    .await
    .unwrap();
    let app = runtime.router();

    let (status, created) = call(
        &app,
        Method::POST,
        "/api/entities/article",
        Some(json!({"fields": {"title": "Hello"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["fields"]["state"], "draft");
    let article_id = created["id"].as_str().unwrap().to_string();
    let article_uri = format!("/api/entities/article/{article_id}");

    let (status, published) = call(
        &app,
        Method::PATCH,
        &article_uri,
        Some(json!({"version": 1, "fields": {"state": "published"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(published["fields"]["state"], "published");
    assert_eq!(published["fields"]["flag"], true);
    assert_eq!(published["fields"]["score"], 10);

    let (status, invalid) = call(
        &app,
        Method::PATCH,
        &article_uri,
        Some(json!({"version": 2, "fields": {"state": "draft"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(invalid["error"]["code"], "INVALID_TRANSITION");

    let (status, wrong_initial) = call(
        &app,
        Method::POST,
        "/api/entities/article",
        Some(json!({"fields": {"title": "Jump", "state": "published"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(wrong_initial["error"]["code"], "WORKFLOW_VIOLATION");
}

#[tokio::test]
async fn workflow_expression_set_actions_apply_before_guards() {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: workflow-expression
  name: Workflow Expression
entities:
  issue:
    fields:
      title:
        type: string
        required: true
      status:
        type: enum
        values: [open, done]
      resolution:
        type: string
      count:
        type: integer
workflows:
  issue:
    field: status
    initial: open
    transitions:
      - from: open
        to: done
        guard: 'resolution == "Done: Fix" && count == 2'
        set:
          resolution:
            expression: 'concat("Done: ", title)'
          count:
            expression: "1 + 1"
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).unwrap();
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions::default(),
    )
    .await
    .unwrap();
    let app = runtime.router();

    let (status, created) = call(
        &app,
        Method::POST,
        "/api/entities/issue",
        Some(json!({"fields": {"title": "Fix"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let issue_id = created["id"].as_str().unwrap().to_string();
    let issue_uri = format!("/api/entities/issue/{issue_id}");

    let (status, done) = call(
        &app,
        Method::PATCH,
        &issue_uri,
        Some(json!({"version": 1, "fields": {"status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(done["fields"]["resolution"], "Done: Fix");
    assert_eq!(done["fields"]["count"], 2);
}

#[tokio::test]
async fn workflow_guards_and_audit_history() {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: workflow-audit
  name: Workflow Audit
entities:
  role:
    fields:
      name:
        type: string
        required: true
  user:
    fields:
      name:
        type: string
        required: true
      email:
        type: email
        required: true
      role:
        type: reference
        target: role
  ticket:
    fields:
      title:
        type: string
        required: true
      status:
        type: enum
        values: [open, in_progress, done]
      assignee:
        type: reference
        target: user
      resolution:
        type: string
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    ticket:
      read:
        roles: [admin, member]
        where: 'actor.role == "admin" || assignee.id == actor.id'
      create:
        roles: [admin, member]
      update:
        roles: [admin, member]
        where: 'actor.role == "admin" || assignee.id == actor.id'
workflows:
  ticket:
    field: status
    initial: open
    transitions:
      - from: open
        to: in_progress
        guard: "assignee.id != null"
        roles: [admin, member]
      - from: in_progress
        to: done
        guard: 'actor.role == "admin"'
        roles: [admin, member]
        set:
          resolution: done
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).expect("valid guarded model");
    let storage = SharedStorage::new();
    let (admin_id, member_id) = {
        let mut inner = storage.inner.lock().await;
        inner
            .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
            .await
            .unwrap();
        inner.begin_transaction().await.unwrap();
        let admin_role = inner
            .insert(
                "role",
                NewRecord::new(BTreeMap::from([(
                    "name".to_string(),
                    DataValue::String("admin".to_string()),
                )])),
            )
            .await
            .unwrap();
        let member_role = inner
            .insert(
                "role",
                NewRecord::new(BTreeMap::from([(
                    "name".to_string(),
                    DataValue::String("member".to_string()),
                )])),
            )
            .await
            .unwrap();
        let admin = inner
            .insert(
                "user",
                NewRecord::new(BTreeMap::from([
                    ("name".to_string(), DataValue::String("Alice".to_string())),
                    (
                        "email".to_string(),
                        DataValue::String("alice@example.com".to_string()),
                    ),
                    ("role".to_string(), DataValue::Uuid(admin_role.id)),
                ])),
            )
            .await
            .unwrap();
        let member = inner
            .insert(
                "user",
                NewRecord::new(BTreeMap::from([
                    ("name".to_string(), DataValue::String("Bob".to_string())),
                    (
                        "email".to_string(),
                        DataValue::String("bob@example.com".to_string()),
                    ),
                    ("role".to_string(), DataValue::Uuid(member_role.id)),
                ])),
            )
            .await
            .unwrap();
        inner.commit_transaction().await.unwrap();
        (admin.id.to_string(), member.id.to_string())
    };
    let runtime = Runtime::new(Box::new(storage), model, RuntimeOptions::default())
        .await
        .expect("start guarded runtime");
    let app = runtime.router();
    let admin = admin_id.as_str();
    let member = member_id.as_str();

    let (status, created) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/ticket",
        Some(json!({"fields": {"title": "Guarded"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let ticket_id = created["id"].as_str().unwrap().to_string();
    let ticket_uri = format!("/api/entities/ticket/{ticket_id}");
    let history_uri = format!("/api/entities/ticket/{ticket_id}/history");

    let (status, denied_history) =
        call_as_actor(&app, member, Method::GET, &history_uri, None).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(denied_history["error"]["code"], "FORBIDDEN");
    let (status, unauthorized) = call_as(&app, None, Method::GET, &history_uri, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(unauthorized["error"]["code"], "UNAUTHENTICATED");

    let (status, guard_failure) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &ticket_uri,
        Some(json!({"version": 1, "fields": {"status": "in_progress"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(guard_failure["error"]["code"], "WORKFLOW_VIOLATION");
    let (_, unchanged) = call_as_actor(&app, admin, Method::GET, &ticket_uri, None).await;
    assert_eq!(unchanged["version"], 1);
    assert_eq!(unchanged["fields"]["status"], "open");
    let (status, empty_history) = call_as_actor(&app, admin, Method::GET, &history_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(empty_history["total"], 0);

    let (status, in_progress) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &ticket_uri,
        Some(json!({
            "version": 1,
            "fields": {"status": "in_progress", "assignee": member_id},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(in_progress["version"], 2);
    assert_eq!(in_progress["fields"]["assignee"], member_id);

    let (status, member_guard_failure) = call_as_actor(
        &app,
        member,
        Method::PATCH,
        &ticket_uri,
        Some(json!({"version": 2, "fields": {"status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(member_guard_failure["error"]["code"], "WORKFLOW_VIOLATION");
    let (_, still_in_progress) = call_as_actor(&app, admin, Method::GET, &ticket_uri, None).await;
    assert_eq!(still_in_progress["version"], 2);
    assert_eq!(still_in_progress["fields"]["status"], "in_progress");
    assert_eq!(still_in_progress["fields"]["resolution"], Value::Null);

    let (status, done) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &ticket_uri,
        Some(json!({"version": 2, "fields": {"status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(done["version"], 3);
    assert_eq!(done["fields"]["resolution"], "done");

    let (status, history) = call_as_actor(&app, admin, Method::GET, &history_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(history["total"], 2);
    assert_eq!(history["items"][0]["from"], "open");
    assert_eq!(history["items"][0]["to"], "in_progress");
    assert_eq!(history["items"][0]["entity"], "ticket");
    assert_eq!(history["items"][0]["record_id"], ticket_id);
    assert_eq!(history["items"][0]["actor_id"], admin_id);
    assert_eq!(history["items"][0]["actor_role"], "admin");
    assert!(history["items"][0]["occurred_at"].as_str().is_some());
    assert_eq!(history["items"][1]["from"], "in_progress");
    assert_eq!(history["items"][1]["to"], "done");

    let (status, paged) = call_as_actor(
        &app,
        admin,
        Method::GET,
        &format!("{history_uri}?limit=1&offset=1"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(paged["total"], 2);
    assert_eq!(paged["limit"], 1);
    assert_eq!(paged["offset"], 1);
    assert_eq!(paged["items"].as_array().unwrap().len(), 1);
    assert_eq!(paged["items"][0]["to"], "done");

    let csv_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("{history_uri}?format=csv"))
                .header("x-dadl-actor", admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(csv_response.status(), StatusCode::OK);
    let content_type = csv_response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(content_type.starts_with("text/csv"), "{content_type}");
    let disposition = csv_response
        .headers()
        .get("content-disposition")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(
        disposition.contains("attachment; filename="),
        "{disposition}"
    );
    let csv_bytes = axum::body::to_bytes(csv_response.into_body(), usize::MAX)
        .await
        .unwrap();
    let csv_text = String::from_utf8(csv_bytes.to_vec()).unwrap();
    let lines: Vec<&str> = csv_text.lines().collect();
    assert_eq!(
        lines[0],
        "id,entity,record_id,from,to,actor_id,actor_role,occurred_at"
    );
    assert_eq!(lines.len(), 3);
    assert!(lines[1].contains(&format!(
        ",ticket,{ticket_id},open,in_progress,{admin_id},admin,"
    )));
    assert!(lines[2].contains(&format!(
        ",ticket,{ticket_id},in_progress,done,{admin_id},admin,"
    )));

    let (status, bad_format) = call_as_actor(
        &app,
        admin,
        Method::GET,
        &format!("{history_uri}?format=xml"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_format["error"]["code"], "INVALID_QUERY");

    let missing_id = "00000000-0000-0000-0000-000000000000";
    let (status, missing_record) = call_as_actor(
        &app,
        admin,
        Method::GET,
        &format!("/api/entities/ticket/{missing_id}/history"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(missing_record["error"]["code"], "NOT_FOUND");
    let (status, missing_entity) = call_as_actor(
        &app,
        admin,
        Method::GET,
        &format!("/api/entities/ghost/{missing_id}/history"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(missing_entity["error"]["code"], "NOT_FOUND");
}

#[tokio::test]
async fn failed_transaction_discards_workflow_audit() {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: audit-rollback
  name: Audit Rollback
entities:
  ticket:
    fields:
      status:
        type: enum
        values: [open, done]
workflows:
  ticket:
    field: status
    initial: open
    transitions:
      - from: open
        to: done
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).expect("valid model");
    let mut storage = SharedStorage::new();
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
        .await
        .unwrap();

    let outside = storage
        .append_workflow_audit(NewWorkflowAuditEntry {
            entity: "ticket".to_string(),
            record_id: uuid::Uuid::new_v4(),
            from_state: "open".to_string(),
            to_state: "done".to_string(),
            actor_id: None,
            actor_role: None,
        })
        .await
        .expect_err("audit append outside transaction must fail");
    assert!(matches!(outside, DataError::AdapterFailure { .. }));

    storage.begin_transaction().await.unwrap();
    let rolled_back = storage
        .insert("ticket", NewRecord::new(BTreeMap::new()))
        .await
        .unwrap();
    storage
        .append_workflow_audit(NewWorkflowAuditEntry {
            entity: "ticket".to_string(),
            record_id: rolled_back.id,
            from_state: "open".to_string(),
            to_state: "done".to_string(),
            actor_id: None,
            actor_role: None,
        })
        .await
        .unwrap();
    storage.rollback_transaction().await.unwrap();

    storage.begin_transaction().await.unwrap();
    let committed = storage
        .insert("ticket", NewRecord::new(BTreeMap::new()))
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();

    let page = storage
        .workflow_history("ticket", committed.id, PageRequest::new(50, 0))
        .await
        .unwrap();
    assert_eq!(page.total, 0);
    let missing = storage
        .workflow_history("ticket", rolled_back.id, PageRequest::new(50, 0))
        .await
        .expect_err("rolled-back record history must be missing");
    assert!(matches!(missing, DataError::NotFound { .. }));
}

#[tokio::test]
async fn json_type_mapping_round_trips_and_reports_errors() {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: types
  name: Types
entities:
  item:
    fields:
      amount:
        type: decimal
        required: true
      day:
        type: date
      at:
        type: datetime
      flag:
        type: boolean
      count:
        type: integer
      contact:
        type: email
      code:
        type: string
        unique: true
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).expect("valid typed model");
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions::default(),
    )
    .await
    .expect("start runtime");
    let app = runtime.router();

    let (status, created) = call(
        &app,
        Method::POST,
        "/api/entities/item",
        Some(json!({
            "fields": {
                "amount": "12.3400",
                "day": "2026-12-17",
                "at": "2026-12-17T12:00:00Z",
                "flag": true,
                "count": 7,
                "contact": "a@b.c",
                "code": "A1",
            },
            "extra": {"meta": {"n": 1}},
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["fields"]["amount"], "12.3400");
    assert_eq!(created["fields"]["day"], "2026-12-17");
    assert_eq!(created["fields"]["at"], "2026-12-17T12:00:00Z");
    assert_eq!(created["fields"]["flag"], true);
    assert_eq!(created["fields"]["count"], 7);
    assert_eq!(created["fields"]["contact"], "a@b.c");
    assert_eq!(created["extra"]["meta"]["n"], 1);
    let item_id = created["id"].as_str().expect("item id");

    let uri = format!("/api/entities/item/{item_id}");
    let (status, patched_number) = call(
        &app,
        Method::PATCH,
        &uri,
        Some(json!({"version": 1, "fields": {"amount": 99.5}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patched_number["fields"]["amount"], "99.5");

    let (status, patched_string) = call(
        &app,
        Method::PATCH,
        &uri,
        Some(json!({"version": 2, "fields": {"amount": "5.50"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patched_string["fields"]["amount"], "5.50");

    let (status, bad_decimal) = call(
        &app,
        Method::PATCH,
        &uri,
        Some(json!({"version": 3, "fields": {"amount": "not-a-decimal"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(bad_decimal["error"]["code"], "CHECK_VIOLATION");

    let (status, bad_name_type) = call(
        &app,
        Method::POST,
        "/api/entities/item",
        Some(json!({"fields": {"amount": "1", "code": "A2", "day": 42}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(bad_name_type["error"]["code"], "CHECK_VIOLATION");

    let (status, missing_required) = call(
        &app,
        Method::POST,
        "/api/entities/item",
        Some(json!({"fields": {"code": "A3"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(missing_required["error"]["code"], "NOT_NULL_VIOLATION");

    let (status, duplicate) = call(
        &app,
        Method::POST,
        "/api/entities/item",
        Some(json!({"fields": {"amount": "1", "code": "A1"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(duplicate["error"]["code"], "UNIQUE_VIOLATION");

    let (status, bad_json) = {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/entities/item")
            .header("content-type", "application/json")
            .body(Body::from("{not-json"))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        (status, body)
    };
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_json["error"]["code"], "INVALID_JSON");

    let (status, unknown) = call(
        &app,
        Method::POST,
        "/api/entities/unknown",
        Some(json!({"fields": {}})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(unknown["error"]["code"], "NOT_FOUND");
}

#[tokio::test]
async fn computed_chains_nested_references_and_cycles_evaluate() {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: chain
  name: Chain
entities:
  team:
    fields:
      name:
        type: string
        required: true
  user:
    fields:
      name:
        type: string
        required: true
      team:
        type: reference
        target: team
  task:
    fields:
      title:
        type: string
        required: true
      owner:
        type: reference
        target: user
      owner_name:
        type: string
        computed: 'coalesce(owner.name, "Nobody")'
      owner_team:
        type: string
        computed: 'coalesce(owner.team.name, "No team")'
      label:
        type: string
        computed: 'concat(title, " / ", owner_name)'
  node:
    fields:
      name:
        type: string
        required: true
      parent:
        type: reference
        target: node
      label:
        type: string
        computed: 'name'
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).expect("valid chain model");
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions::default(),
    )
    .await
    .expect("start runtime");
    let app = runtime.router();

    let (_, team) = call(
        &app,
        Method::POST,
        "/api/entities/team",
        Some(json!({"fields": {"name": "Core"}})),
    )
    .await;
    let team_id = team["id"].as_str().unwrap().to_string();
    let (_, user) = call(
        &app,
        Method::POST,
        "/api/entities/user",
        Some(json!({"fields": {"name": "Alice", "team": team_id}})),
    )
    .await;
    let user_id = user["id"].as_str().unwrap().to_string();

    let (status, task) = call(
        &app,
        Method::POST,
        "/api/entities/task",
        Some(json!({"fields": {"title": "Ship", "owner": user_id}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task["computed"]["owner_name"], "Alice");
    assert_eq!(task["computed"]["owner_team"], "Core");
    assert_eq!(task["computed"]["label"], "Ship / Alice");

    let (status, orphan) = call(
        &app,
        Method::POST,
        "/api/entities/task",
        Some(json!({"fields": {"title": "Unknown"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(orphan["computed"]["owner_name"], "Nobody");
    assert_eq!(orphan["computed"]["owner_team"], "No team");
    assert_eq!(orphan["computed"]["label"], "Unknown / Nobody");

    let (status, bad_ref) = call(
        &app,
        Method::POST,
        "/api/entities/task",
        Some(json!({"fields": {"title": "Bad", "owner": "not-a-uuid"}})),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(bad_ref["error"]["code"], "CHECK_VIOLATION");

    let (_, node) = call(
        &app,
        Method::POST,
        "/api/entities/node",
        Some(json!({"fields": {"name": "A"}})),
    )
    .await;
    let node_id = node["id"].as_str().unwrap().to_string();
    let node_uri = format!("/api/entities/node/{node_id}");
    let (status, cyclic) = call(
        &app,
        Method::PATCH,
        &node_uri,
        Some(json!({"version": 1, "fields": {"parent": node_id}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(cyclic["computed"]["label"], "A");
    let (status, read) = call(&app, Method::GET, &node_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(read["computed"]["label"], "A");
}

#[tokio::test]
async fn materialized_computed_fields_stay_out_of_api_fields_and_refresh() {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: materialized-api
  name: Materialized Api
entities:
  user:
    fields:
      name:
        type: string
        required: true
  task:
    fields:
      title:
        type: string
        required: true
      owner:
        type: reference
        target: user
      owner_name:
        type: string
        computed: 'coalesce(owner.name, "Nobody")'
        materialized: true
      label:
        type: string
        computed: 'concat(title, " / ", owner_name)'
        materialized: true
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).expect("valid materialized model");
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions::default(),
    )
    .await
    .expect("start runtime");
    let app = runtime.router();

    let (_, user) = call(
        &app,
        Method::POST,
        "/api/entities/user",
        Some(json!({"fields": {"name": "Alice"}})),
    )
    .await;
    let user_id = user["id"].as_str().unwrap().to_string();
    let user_uri = format!("/api/entities/user/{user_id}");

    let (status, task) = call(
        &app,
        Method::POST,
        "/api/entities/task",
        Some(json!({"fields": {"title": "Ship", "owner": user_id}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task["computed"]["owner_name"], "Alice");
    assert_eq!(task["computed"]["label"], "Ship / Alice");
    assert!(task["fields"].get("owner_name").is_none());
    assert!(task["fields"].get("label").is_none());
    let task_id = task["id"].as_str().unwrap().to_string();
    let task_uri = format!("/api/entities/task/{task_id}");

    let (status, write_computed) = call(
        &app,
        Method::POST,
        "/api/entities/task",
        Some(json!({"fields": {"title": "Bad", "owner_name": "Injected"}})),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(write_computed["error"]["code"], "SCHEMA_CONFLICT");

    let (status, _) = call(
        &app,
        Method::PATCH,
        &user_uri,
        Some(json!({"version": 1, "fields": {"name": "Bob"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, refreshed) = call(&app, Method::GET, &task_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(refreshed["computed"]["owner_name"], "Bob");
    assert_eq!(refreshed["computed"]["label"], "Ship / Bob");
    assert!(refreshed["fields"].get("owner_name").is_none());
    assert!(refreshed["fields"].get("label").is_none());
}

#[tokio::test]
async fn startup_audit_retention_prunes_old_history() {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: audit-startup
  name: Audit Startup
entities:
  note:
    fields:
      title:
        type: string
        required: true
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).unwrap();
    let mut storage = InMemoryStorage::new();
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
        .await
        .unwrap();
    storage.begin_transaction().await.unwrap();
    let note = storage
        .insert(
            "note",
            NewRecord::new(BTreeMap::from([(
                "title".to_string(),
                DataValue::String("One".to_string()),
            )])),
        )
        .await
        .unwrap();
    storage
        .append_workflow_audit(NewWorkflowAuditEntry {
            entity: "note".to_string(),
            record_id: note.id,
            from_state: "open".to_string(),
            to_state: "done".to_string(),
            actor_id: None,
            actor_role: None,
        })
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();

    let runtime = Runtime::new(
        Box::new(storage),
        model,
        RuntimeOptions {
            security: dadl_runtime::SecurityOptions {
                audit_retention_days: Some(0),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
    .expect("start runtime with retention");
    let app = runtime.router();
    let history_uri = format!("/api/entities/note/{}/history", note.id);
    let (status, history) = call(&app, Method::GET, &history_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(history["total"], 0);
}

#[tokio::test]
async fn periodic_audit_retention_prunes_new_entries() {
    let source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: periodic-audit
  name: Periodic Audit
entities:
  note:
    fields:
      title:
        type: string
        required: true
      status:
        type: enum
        values: [open, done]
workflows:
  note:
    field: status
    initial: open
    transitions:
      - from: open
        to: done
"#;
    let model = load_model_str(source, DocumentFormat::Yaml).unwrap();
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions {
            security: dadl_runtime::SecurityOptions {
                audit_retention_days: Some(0),
                audit_retention_interval_seconds: 1,
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
    .expect("start runtime with periodic retention");
    let app = runtime.router();
    let (status, note) = call(
        &app,
        Method::POST,
        "/api/entities/note",
        Some(json!({"fields": {"title": "One"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let note_uri = format!("/api/entities/note/{}", note["id"].as_str().unwrap());
    let (status, _) = call(
        &app,
        Method::PATCH,
        &note_uri,
        Some(json!({"version": 1, "fields": {"status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let history_uri = format!("{note_uri}/history");
    let (status, history) = call(&app, Method::GET, &history_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(history["total"], 1);

    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        let (status, history) = call(&app, Method::GET, &history_uri, None).await;
        assert_eq!(status, StatusCode::OK);
        if history["total"] == 0 {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "periodic audit retention did not prune history: {history}"
        );
    }
}

#[tokio::test]
async fn runtime_requires_enabled_plugin_capabilities() {
    let data_core_only = r#"
version: 1
plugins:
  - "@dadl/plugin-data-core"
application:
  id: plugin-gate
  name: Plugin Gate
entities:
  note:
    fields:
      title:
        type: string
"#;
    let model = load_model_str(data_core_only, DocumentFormat::Yaml).unwrap();
    let error = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions::default(),
    )
    .await
    .err()
    .expect("data-core only model must fail runtime gating");
    let message = error.to_string();
    assert!(
        message.contains("@dadl/plugin-runtime-http"),
        "unexpected error: {message}"
    );

    let runtime_http_only = r#"
version: 1
plugins:
  - "@dadl/plugin-data-core"
  - "@dadl/plugin-runtime-http"
application:
  id: plugin-gate-storage
  name: Plugin Gate Storage
entities:
  note:
    fields:
      title:
        type: string
"#;
    let model = load_model_str(runtime_http_only, DocumentFormat::Yaml).unwrap();
    let error = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions::default(),
    )
    .await
    .err()
    .expect("model without storage plugin must fail runtime gating");
    assert!(
        error.to_string().contains("@dadl/plugin-storage-memory"),
        "unexpected error: {error}"
    );
}

#[tokio::test]
async fn runtime_hot_reloads_model_and_computed_fields() {
    let source_v1 = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: hot-reload
  name: Hot Reload
entities:
  note:
    fields:
      title:
        type: string
        required: true
      summary:
        type: string
        computed: 'title'
"#;
    let source_v2 = source_v1.replace("computed: 'title'", "computed: 'concat(title, \"!\")'");
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        load_model_str(source_v1, DocumentFormat::Yaml).unwrap(),
        RuntimeOptions::default(),
    )
    .await
    .unwrap();
    let app = runtime.router();
    let (status, note) = call(
        &app,
        Method::POST,
        "/api/entities/note",
        Some(json!({"fields": {"title": "One"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(note["computed"]["summary"], "One");
    let note_uri = format!("/api/entities/note/{}", note["id"].as_str().unwrap());

    let model_v2 = load_model_str(&source_v2, DocumentFormat::Yaml).unwrap();
    assert!(runtime.reload_model(model_v2).await.unwrap());
    assert_eq!(runtime.model().version, 2);
    let (status, model) = call(&app, Method::GET, "/api/model", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(model["version"], 2);
    let (status, reloaded) = call(&app, Method::GET, &note_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(reloaded["computed"]["summary"], "One!");

    let same_v2 = load_model_str(&source_v2, DocumentFormat::Yaml).unwrap();
    assert!(!runtime.reload_model(same_v2).await.unwrap());

    let mut invalid_schema = load_model_str(&source_v2, DocumentFormat::Yaml).unwrap();
    let note_model = invalid_schema.entities.get_mut("note").unwrap();
    note_model.fields.remove("summary");
    note_model.fields.remove("title");
    let error = runtime.reload_model(invalid_schema).await.unwrap_err();
    assert!(
        error.to_string().contains("destructive"),
        "unexpected error: {error}"
    );
    assert_eq!(runtime.model().version, 2);
    let (status, still) = call(&app, Method::GET, &note_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(still["computed"]["summary"], "One!");
}

#[tokio::test]
async fn runtime_watcher_hot_reloads_changed_model_file() {
    let source_v1 = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: watched-model
  name: Watched Model
entities:
  note:
    fields:
      title:
        type: string
        required: true
      summary:
        type: string
        computed: 'title'
"#;
    let source_v2 = source_v1.replace("computed: 'title'", "computed: 'concat(title, \"!\")'");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("dadl-watch-{}-{nanos}.yaml", std::process::id()));
    std::fs::write(&path, source_v1).unwrap();
    let model = load_model_str(source_v1, DocumentFormat::Yaml).unwrap();
    let runtime = Runtime::new(
        Box::new(InMemoryStorage::new()),
        model,
        RuntimeOptions {
            model_watch_path: Some(path.clone()),
            model_watch_interval_seconds: 1,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    let app = runtime.router();
    let (status, note) = call(
        &app,
        Method::POST,
        "/api/entities/note",
        Some(json!({"fields": {"title": "Watch"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(note["computed"]["summary"], "Watch");
    let note_uri = format!("/api/entities/note/{}", note["id"].as_str().unwrap());

    std::fs::write(&path, source_v2).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        let (status, model) = call(&app, Method::GET, "/api/model", None).await;
        let (_, record) = call(&app, Method::GET, &note_uri, None).await;
        if status == StatusCode::OK
            && model["version"] == 2
            && record["computed"]["summary"] == "Watch!"
        {
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "watcher did not reload model: model={model} record={record}"
        );
    }
    let _ = std::fs::remove_file(path);
}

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

const BASE_MODEL: &str = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: sync
  name: Sync
entities:
  note:
    fields:
      title:
        type: string
        required: true
      summary:
        type: string
        computed: 'title'
"#;

#[tokio::test]
async fn startup_schema_sync_skips_identical_and_upgrades_model() {
    let shared = SharedStorage::new();
    let model_v1 = load_model_str(BASE_MODEL, DocumentFormat::Yaml).unwrap();
    let runtime1 = Runtime::new(
        Box::new(shared.clone()),
        model_v1,
        RuntimeOptions::default(),
    )
    .await
    .expect("initial start");
    assert_eq!(runtime1.model().version, 1);
    let state = runtime1.schema_state().await.unwrap();
    assert_eq!(state.migrations.len(), 1);
    assert_eq!(state.active_model.as_ref().unwrap().version, 1);
    let app1 = runtime1.router();
    let (status, created) = call(
        &app1,
        Method::POST,
        "/api/entities/note",
        Some(json!({"fields": {"title": "Hello"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["computed"]["summary"], "Hello");
    let note_id = created["id"].as_str().unwrap().to_string();

    let runtime2 = Runtime::new(
        Box::new(shared.clone()),
        load_model_str(BASE_MODEL, DocumentFormat::Yaml).unwrap(),
        RuntimeOptions::default(),
    )
    .await
    .expect("identical restart");
    assert_eq!(runtime2.model().version, 1);
    let state = runtime2.schema_state().await.unwrap();
    assert_eq!(state.migrations.len(), 1);
    let app2 = runtime2.router();
    let (status, persisted) = call(
        &app2,
        Method::GET,
        &format!("/api/entities/note/{note_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(persisted["computed"]["summary"], "Hello");

    let upgraded_source = BASE_MODEL
        .replace("computed: 'title'", "computed: 'concat(title, \"!\")'")
        .replace(
            "      summary:",
            "      tag:\n        type: string\n      summary:",
        );
    let runtime3 = Runtime::new(
        Box::new(shared.clone()),
        load_model_str(&upgraded_source, DocumentFormat::Yaml).unwrap(),
        RuntimeOptions::default(),
    )
    .await
    .expect("upgrade start");
    assert_eq!(runtime3.model().version, 2);
    let state = runtime3.schema_state().await.unwrap();
    assert_eq!(state.migrations.len(), 2);
    assert_eq!(state.active_model.as_ref().unwrap().version, 2);
    let app3 = runtime3.router();
    let (status, upgraded) = call(
        &app3,
        Method::GET,
        &format!("/api/entities/note/{note_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(upgraded["computed"]["summary"], "Hello!");
    assert_eq!(upgraded["fields"]["tag"], Value::Null);

    let invalid_source = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: bad
  name: Bad
entities:
  note:
    fields:
      summary:
        type: string
        computed: 'missing + 1'
"#;
    let invalid = load_model_str(invalid_source, DocumentFormat::Yaml).unwrap_err();
    assert!(matches!(invalid, RuntimeError::InvalidModel(_)));
}

#[tokio::test]
async fn startup_migration_failure_aborts_and_backfills_can_be_configured() {
    let shared = SharedStorage::new();
    let model_v1 = load_model_str(BASE_MODEL, DocumentFormat::Yaml).unwrap();
    let runtime = Runtime::new(
        Box::new(shared.clone()),
        model_v1,
        RuntimeOptions::default(),
    )
    .await
    .expect("initial start");
    let app = runtime.router();
    let (status, _) = call(
        &app,
        Method::POST,
        "/api/entities/note",
        Some(json!({"fields": {"title": "Existing"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    let failing_source = BASE_MODEL.replace(
        "      summary:",
        "      code:\n        type: string\n        required: true\n      summary:",
    );
    let failing_model = load_model_str(&failing_source, DocumentFormat::Yaml).unwrap();
    let result = Runtime::new(
        Box::new(shared.clone()),
        failing_model.clone(),
        RuntimeOptions::default(),
    )
    .await;
    assert!(matches!(
        result,
        Err(RuntimeError::Storage(DataError::ConstraintViolation {
            kind: ConstraintKind::NotNull,
            ..
        }))
    ));
    let state = shared.schema_state().await.unwrap();
    assert_eq!(state.active_model.as_ref().unwrap().version, 1);
    assert_eq!(state.migrations.len(), 2);
    assert_eq!(
        state.migrations.last().unwrap().status,
        dadl_data::MigrationStatus::Failed
    );

    let mut backfills = std::collections::BTreeMap::new();
    backfills.insert(
        "note.code".to_string(),
        dadl_data::DataValue::String("C1".to_string()),
    );
    let runtime_backfilled = Runtime::new(
        Box::new(shared.clone()),
        failing_model,
        RuntimeOptions {
            allow_destructive: false,
            backfills,
            ..Default::default()
        },
    )
    .await
    .expect("backfilled start");
    assert_eq!(runtime_backfilled.model().version, 2);
    let app_backfilled = runtime_backfilled.router();
    let (status, listed) = call(
        &app_backfilled,
        Method::GET,
        "/api/entities/note?limit=10&offset=0",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["total"], 1);
    assert_eq!(listed["items"][0]["fields"]["code"], "C1");
}
