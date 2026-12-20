use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use dadl_data::{
    ApplyOptions, ConstraintKind, DataError, DataValue, NewRecord, NewWorkflowAuditEntry,
    SchemaPlanner, StoragePort,
};
use dadl_data_postgres::PostgresStorage;
use dadl_parser::DocumentFormat;
use dadl_runtime::{
    Runtime, RuntimeError, RuntimeOptions, SecurityOptions, load_model, load_model_str,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use tower::ServiceExt;
use uuid::Uuid;

fn example_path() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/issue-tracker/dadl.yaml")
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

async fn call_as_actor(
    app: &Router,
    actor: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    call_as(app, Some(actor), method, uri, body).await
}

#[tokio::test]
async fn postgres_issue_tracker_vertical_slice_and_restarts() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres runtime test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("rt-{}", Uuid::new_v4().simple());
    let mut storage = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres adapter");
    let mut model = load_model(&example_path()).expect("load issue tracker model");
    model.application.id = app_id.clone();
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
        .await
        .expect("bootstrap schema");
    storage.begin_transaction().await.unwrap();
    let admin_role = storage
        .insert(
            "role",
            NewRecord::new(BTreeMap::from([(
                "name".to_string(),
                DataValue::String("admin".to_string()),
            )])),
        )
        .await
        .unwrap();
    let member_role = storage
        .insert(
            "role",
            NewRecord::new(BTreeMap::from([(
                "name".to_string(),
                DataValue::String("member".to_string()),
            )])),
        )
        .await
        .unwrap();
    let admin_user = storage
        .insert(
            "user",
            NewRecord::new(BTreeMap::from([
                ("name".to_string(), DataValue::String("Root".to_string())),
                (
                    "email".to_string(),
                    DataValue::String("root@example.com".to_string()),
                ),
                ("role".to_string(), DataValue::Uuid(admin_role.id)),
            ])),
        )
        .await
        .unwrap();
    let member_user = storage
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
    storage.commit_transaction().await.unwrap();
    let admin_id = admin_user.id.to_string();
    let member_id = member_user.id.to_string();
    let runtime = Runtime::new(Box::new(storage), model, RuntimeOptions::default())
        .await
        .expect("start postgres runtime");
    assert_eq!(runtime.model().version, 1);
    let state = runtime.schema_state().await.unwrap();
    assert_eq!(state.migrations.len(), 1);
    let app = runtime.router();
    let admin = admin_id.as_str();

    let (status, role) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/role",
        Some(json!({"fields": {"name": "developer"}})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let role_id = role["id"].as_str().unwrap().to_string();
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
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let user_id = user["id"].as_str().unwrap().to_string();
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
    assert_eq!(issue["computed"]["display"], "Fix bug [open]");
    assert_eq!(issue["computed"]["assignee_label"], "Alice");
    let issue_id = issue["id"].as_str().unwrap().to_string();

    let issue_uri = format!("/api/entities/issue/{issue_id}");
    let (status, denied_transition) = call_as_actor(
        &app,
        &member_id,
        Method::PATCH,
        &issue_uri,
        Some(json!({"version": 1, "fields": {"status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(denied_transition["error"]["code"], "FORBIDDEN");
    let (status, patched) = call_as_actor(
        &app,
        admin,
        Method::PATCH,
        &issue_uri,
        Some(json!({"version": 1, "fields": {"status": "done"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(patched["version"], 2);
    assert_eq!(patched["fields"]["status"], "done");
    assert_eq!(patched["fields"]["resolution"], "done");
    assert_eq!(patched["computed"]["display"], "Fix bug [done]");

    let (status, history) = call_as_actor(
        &app,
        admin,
        Method::GET,
        &format!("{issue_uri}/history"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(history["total"], 1);
    assert_eq!(history["items"][0]["from"], "open");
    assert_eq!(history["items"][0]["to"], "done");
    assert_eq!(history["items"][0]["actor_id"], admin_id);
    assert_eq!(history["items"][0]["actor_role"], "admin");

    let (status, page) = call_as_actor(
        &app,
        admin,
        Method::POST,
        "/api/entities/issue/query",
        Some(json!({
            "filters": [{"field": "status", "op": "eq", "value": "done"}],
            "sort": [{"field": "title", "direction": "asc"}],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["total"], 1);
    assert_eq!(page["items"][0]["computed"]["display"], "Fix bug [done]");

    let (status, denied_missing) = call_as(&app, None, Method::GET, &issue_uri, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(denied_missing["error"]["code"], "UNAUTHENTICATED");
    let (status, denied_member) = call_as_actor(
        &app,
        &member_id,
        Method::DELETE,
        &format!("{issue_uri}?version=2"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(denied_member["error"]["code"], "FORBIDDEN");

    // Identical restart skips migration and keeps records/computed results.
    let storage2 = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres adapter for restart");
    let mut model2 = load_model(&example_path()).unwrap();
    model2.application.id = app_id.clone();
    let runtime2 = Runtime::new(Box::new(storage2), model2, RuntimeOptions::default())
        .await
        .expect("identical restart");
    assert_eq!(runtime2.model().version, 1);
    assert_eq!(runtime2.schema_state().await.unwrap().migrations.len(), 1);
    let app2 = runtime2.router();
    let (status, persisted) = call_as_actor(&app2, admin, Method::GET, &issue_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(persisted["version"], 2);
    assert_eq!(persisted["fields"]["status"], "done");
    assert_eq!(persisted["computed"]["display"], "Fix bug [done]");
    assert_eq!(persisted["computed"]["assignee_label"], "Alice");
    let (status, persisted_history) = call_as_actor(
        &app2,
        admin,
        Method::GET,
        &format!("{issue_uri}/history"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(persisted_history["total"], 1);
    assert_eq!(persisted_history["items"][0]["to"], "done");

    // Modified model bumps revision, adds optional field, and updates computed expression.
    let source = std::fs::read_to_string(example_path()).expect("read example model");
    let modified_source = source
        .replace(
            "coalesce(assignee.name, \"Unassigned\")",
            "concat(coalesce(assignee.name, \"Unassigned\"), \"!\")",
        )
        .replace(
            "      display:\n",
            "      estimate:\n        type: integer\n      display:\n",
        );
    let mut modified_model =
        load_model_str(&modified_source, DocumentFormat::Yaml).expect("valid modified model");
    modified_model.application.id = app_id.clone();
    let storage3 = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres adapter for upgrade");
    let runtime3 = Runtime::new(
        Box::new(storage3),
        modified_model,
        RuntimeOptions::default(),
    )
    .await
    .expect("upgrade restart");
    assert_eq!(runtime3.model().version, 2);
    let state3 = runtime3.schema_state().await.unwrap();
    assert_eq!(state3.migrations.len(), 2);
    assert_eq!(state3.active_model.as_ref().unwrap().version, 2);
    let app3 = runtime3.router();
    let (status, upgraded) = call_as_actor(&app3, admin, Method::GET, &issue_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(upgraded["computed"]["assignee_label"], "Alice!");
    assert_eq!(upgraded["computed"]["display"], "Fix bug [done]");
    assert_eq!(upgraded["fields"]["estimate"], Value::Null);

    // Startup migration failure aborts and keeps the previous active version.
    let failing_source = modified_source.replace(
        "      estimate:\n",
        "      mandatory:\n        type: string\n        required: true\n      estimate:\n",
    );
    let mut failing_model =
        load_model_str(&failing_source, DocumentFormat::Yaml).expect("valid failing model");
    failing_model.application.id = app_id.clone();
    let storage4 = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres adapter for failing start");
    let result = Runtime::new(Box::new(storage4), failing_model, RuntimeOptions::default()).await;
    assert!(matches!(
        result,
        Err(RuntimeError::Storage(DataError::ConstraintViolation {
            kind: ConstraintKind::NotNull,
            ..
        }))
    ));
    let inspect = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres adapter for inspection");
    let state4 = inspect.schema_state().await.unwrap();
    assert_eq!(state4.active_model.as_ref().unwrap().version, 2);
    assert_eq!(state4.migrations.len(), 3);
    assert_eq!(
        state4.migrations.last().unwrap().status,
        dadl_data::MigrationStatus::Failed
    );
}

#[tokio::test]
async fn postgres_shared_rate_limit_is_shared_between_runtime_instances() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!(
                "skipping postgres shared rate limit test: DADL_TEST_DATABASE_URL is not set"
            );
            return;
        }
    };
    let app_id = format!("rl-{}", Uuid::new_v4().simple());
    let source = format!(
        r#"version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: {app_id}
  name: Rate Limit Test
entities:
  note:
    fields:
      title:
        type: string
"#
    );
    let model = load_model_str(&source, DocumentFormat::Yaml).unwrap();
    let security = SecurityOptions {
        rate_limit_rps: Some(1),
        rate_limit_shared: true,
        ..Default::default()
    };
    let storage1 = PostgresStorage::connect(&url, &app_id).await.unwrap();
    let runtime1 = Runtime::new(
        Box::new(storage1),
        model.clone(),
        RuntimeOptions {
            security: security.clone(),
            ..Default::default()
        },
    )
    .await
    .expect("start first shared-limit runtime");
    let storage2 = PostgresStorage::connect(&url, &app_id).await.unwrap();
    let runtime2 = Runtime::new(
        Box::new(storage2),
        model,
        RuntimeOptions {
            security,
            ..Default::default()
        },
    )
    .await
    .expect("start second shared-limit runtime");
    let app1 = runtime1.router();
    let app2 = runtime2.router();
    let (status, _) = call_as(&app1, None, Method::GET, "/health", None).await;
    assert_eq!(status, StatusCode::OK);
    let (status, body) = call_as(&app2, None, Method::GET, "/health", None).await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "{body}");
    assert_eq!(body["error"]["code"], "RATE_LIMITED");
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    let (status, _) = call_as(&app2, None, Method::GET, "/health", None).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn runtime_audit_retention_skips_when_maintenance_lock_is_held() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres audit lock test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("al-{}", Uuid::new_v4().simple());
    let source = format!(
        r#"version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: {app_id}
  name: Audit Lock Test
entities:
  note:
    fields:
      title:
        type: string
        required: true
"#
    );
    let model = load_model_str(&source, DocumentFormat::Yaml).unwrap();
    let mut setup = PostgresStorage::connect(&url, &app_id).await.unwrap();
    setup
        .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
        .await
        .unwrap();
    setup.begin_transaction().await.unwrap();
    let note = setup
        .insert(
            "note",
            NewRecord::new(BTreeMap::from([(
                "title".to_string(),
                DataValue::String("One".to_string()),
            )])),
        )
        .await
        .unwrap();
    setup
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
    setup.commit_transaction().await.unwrap();
    drop(setup);

    let mut blocker = PostgresStorage::connect(&url, &app_id).await.unwrap();
    blocker.begin_transaction().await.unwrap();
    assert!(
        blocker
            .try_acquire_maintenance_lock("workflow-audit-prune")
            .await
            .unwrap()
    );

    let skipped_storage = PostgresStorage::connect(&url, &app_id).await.unwrap();
    let skipped = Runtime::new(
        Box::new(skipped_storage),
        model.clone(),
        RuntimeOptions {
            security: SecurityOptions {
                audit_retention_days: Some(0),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
    .expect("runtime starts despite held prune lock");
    let app = skipped.router();
    let history_uri = format!("/api/entities/note/{}/history", note.id);
    let (status, history) = call_as(&app, None, Method::GET, &history_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(history["total"], 1, "{history}");

    blocker.rollback_transaction().await.unwrap();
    drop(blocker);

    let pruned_storage = PostgresStorage::connect(&url, &app_id).await.unwrap();
    let pruned = Runtime::new(
        Box::new(pruned_storage),
        model,
        RuntimeOptions {
            security: SecurityOptions {
                audit_retention_days: Some(0),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .await
    .expect("runtime prunes after lock release");
    let app = pruned.router();
    let (status, history) = call_as(&app, None, Method::GET, &history_uri, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(history["total"], 0, "{history}");
}
