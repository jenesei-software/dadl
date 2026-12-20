use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use dadl_data::{
    ApplyOptions, DataError, DataValue, InMemoryStorage, MigrationRecord, NewRecord, Record,
    RecordId, RecordPatch, SchemaPlan, SchemaPlanner, SchemaState, StorageCapabilities,
    StoragePort,
};
use dadl_parser::DocumentFormat;
use dadl_runtime::{Runtime, RuntimeOptions, load_model_str};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower::ServiceExt;

const MODEL_SOURCE: &str = r#"
version: 1
plugins:
  - "@dadl/preset-app"
application:
  id: record-permissions
  name: Record Permissions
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
  note:
    fields:
      title:
        type: string
        required: true
      owner:
        type: reference
        target: user
      secret:
        type: string
      status:
        type: enum
        values: [draft, published]
      owner_label:
        type: string
        computed: 'coalesce(owner.name, "Unassigned")'
      hidden_label:
        type: string
        computed: 'concat(title, "!")'
permissions:
  user_entity: user
  role_field: role
  role_name_field: name
  policies:
    note:
      read:
        roles: [admin, member]
        where: 'actor.role == "admin" || owner.id == actor.id'
        fields: [title, owner, owner_label]
      create:
        roles: [admin, member]
        fields: [title, owner, status]
      update:
        roles: [admin, member]
        where: 'actor.role == "admin" || owner.id == actor.id'
        fields: [title, status]
      delete: [admin]
"#;

#[derive(Clone)]
struct SharedStorage {
    inner: Arc<Mutex<InMemoryStorage>>,
    query_projections: Arc<Mutex<Vec<Option<Vec<String>>>>>,
}

impl SharedStorage {
    fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(InMemoryStorage::new())),
            query_projections: Arc::new(Mutex::new(Vec::new())),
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
        self.query_projections
            .lock()
            .await
            .push(query.projection.clone());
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

async fn setup() -> (Router, String, String, SharedStorage) {
    let model = load_model_str(MODEL_SOURCE, DocumentFormat::Yaml).unwrap();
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
                    ("name".to_string(), DataValue::String("Admin".to_string())),
                    (
                        "email".to_string(),
                        DataValue::String("admin@example.com".to_string()),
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
                    ("name".to_string(), DataValue::String("Member".to_string())),
                    (
                        "email".to_string(),
                        DataValue::String("member@example.com".to_string()),
                    ),
                    ("role".to_string(), DataValue::Uuid(member_role.id)),
                ])),
            )
            .await
            .unwrap();
        inner.commit_transaction().await.unwrap();
        (admin.id.to_string(), member.id.to_string())
    };
    let runtime = Runtime::new(Box::new(storage.clone()), model, RuntimeOptions::default())
        .await
        .unwrap();
    (runtime.router(), admin_id, member_id, storage)
}

async fn send(
    app: &Router,
    actor: &str,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("x-dadl-actor", actor);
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
async fn auth_me_reports_static_role_hints() {
    let (app, admin, member, _) = setup().await;
    let (status, admin_body) = send(&app, &admin, Method::GET, "/api/auth/me", None).await;
    assert_eq!(status, StatusCode::OK, "{admin_body}");
    assert_eq!(admin_body["authenticated"], true);
    assert_eq!(admin_body["actor_id"], admin);
    assert_eq!(admin_body["role"], "admin");
    assert_eq!(admin_body["permissions_enabled"], true);
    assert_eq!(admin_body["actions"]["note"]["read"]["allowed"], true);
    assert_eq!(admin_body["actions"]["note"]["create"]["allowed"], true);
    assert_eq!(admin_body["actions"]["note"]["update"]["allowed"], true);
    assert_eq!(admin_body["actions"]["note"]["delete"]["allowed"], true);
    let read_fields = admin_body["actions"]["note"]["read"]["fields"]
        .as_array()
        .unwrap();
    assert!(read_fields.iter().any(|field| field == "title"));
    assert!(read_fields.iter().any(|field| field == "owner_label"));

    let (status, member_body) = send(&app, &member, Method::GET, "/api/auth/me", None).await;
    assert_eq!(status, StatusCode::OK, "{member_body}");
    assert_eq!(member_body["authenticated"], true);
    assert_eq!(member_body["role"], "member");
    assert_eq!(member_body["actions"]["note"]["read"]["allowed"], true);
    assert_eq!(member_body["actions"]["note"]["create"]["allowed"], true);
    assert_eq!(member_body["actions"]["note"]["update"]["allowed"], true);
    assert_eq!(member_body["actions"]["note"]["delete"]["allowed"], false);

    let unknown = "00000000-0000-0000-0000-000000000000";
    let (status, unknown_body) = send(&app, unknown, Method::GET, "/api/auth/me", None).await;
    assert_eq!(status, StatusCode::OK, "{unknown_body}");
    assert_eq!(unknown_body["authenticated"], false);
    assert_eq!(unknown_body["actor_id"], Value::Null);
    assert_eq!(unknown_body["role"], Value::Null);
    assert_eq!(unknown_body["permissions_enabled"], true);
    assert_eq!(unknown_body["actions"]["note"]["read"]["allowed"], false);
    assert_eq!(unknown_body["actions"]["note"]["delete"]["allowed"], false);
}

#[tokio::test]
async fn record_conditions_and_field_masking_apply() {
    let (app, admin, member, storage) = setup().await;

    let create = |title: &str, owner: Option<&str>, status: &str| {
        let mut fields = serde_json::Map::new();
        fields.insert("title".to_string(), json!(title));
        fields.insert("owner".to_string(), json!(owner));
        fields.insert("status".to_string(), json!(status));
        json!({"fields": Value::Object(fields)})
    };

    let (status, note1) = send(
        &app,
        &admin,
        Method::POST,
        "/api/entities/note",
        Some(create("Member Note", Some(&member), "draft")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{note1}");
    assert_eq!(note1["fields"]["title"], "Member Note");
    assert_eq!(note1["fields"]["owner"], member);
    assert!(note1["fields"].get("status").is_none());
    assert!(note1["fields"].get("secret").is_none());
    assert_eq!(note1["computed"]["owner_label"], "Member");
    assert!(note1["computed"].get("hidden_label").is_none());
    let note1_id = note1["id"].as_str().unwrap().to_string();

    let (status, note2) = send(
        &app,
        &admin,
        Method::POST,
        "/api/entities/note",
        Some(create("Admin Note", Some(&admin), "published")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{note2}");
    let note2_id = note2["id"].as_str().unwrap().to_string();

    let (status, note3) = send(
        &app,
        &admin,
        Method::POST,
        "/api/entities/note",
        Some(create("Orphan Note", None, "draft")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{note3}");
    let note3_id = note3["id"].as_str().unwrap().to_string();
    assert_eq!(note3["computed"]["owner_label"], "Unassigned");
    assert!(note3["computed"].get("hidden_label").is_none());

    let (status, note4) = send(
        &app,
        &admin,
        Method::POST,
        "/api/entities/note",
        Some(create("Second Member Note", Some(&member), "draft")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{note4}");
    let note4_id = note4["id"].as_str().unwrap().to_string();

    // Record-level read filtering and single-record denial.
    let (status, list) = send(
        &app,
        &member,
        Method::GET,
        "/api/entities/note?limit=10&offset=0",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{list}");
    assert_eq!(list["total"], 2);
    let item_ids: Vec<&str> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect();
    assert!(item_ids.contains(&note1_id.as_str()));
    assert!(item_ids.contains(&note4_id.as_str()));
    for item in list["items"].as_array().unwrap() {
        assert!(item["fields"].get("status").is_none());
        assert!(item["fields"].get("secret").is_none());
        assert!(item["computed"].get("hidden_label").is_none());
    }
    {
        let projections = storage.query_projections.lock().await;
        let projection = projections
            .last()
            .and_then(|projection| projection.as_ref())
            .expect("list query pushes a projection");
        assert_eq!(projection, &vec!["owner".to_string(), "title".to_string()]);
    }

    let (status, admin_list) = send(
        &app,
        &admin,
        Method::GET,
        "/api/entities/note?limit=10&offset=0",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(admin_list["total"], 4);

    let (status, body) = send(
        &app,
        &member,
        Method::GET,
        &format!("/api/entities/note/{note2_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["error"]["code"], "FORBIDDEN");

    let (status, body) = send(
        &app,
        &member,
        Method::GET,
        &format!("/api/entities/note/{note3_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");

    let (status, read) = send(
        &app,
        &member,
        Method::GET,
        &format!("/api/entities/note/{note1_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{read}");
    assert_eq!(read["fields"]["title"], "Member Note");
    assert!(read["fields"].get("status").is_none());
    assert_eq!(read["computed"]["owner_label"], "Member");
    assert!(read["computed"].get("hidden_label").is_none());

    // Query record filtering happens before pagination; hidden fields reject queries.
    let (status, page) = send(
        &app,
        &member,
        Method::POST,
        "/api/entities/note/query",
        Some(json!({
            "sort": [{"field": "title", "direction": "asc"}],
            "limit": 1,
            "offset": 1
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{page}");
    assert_eq!(page["total"], 2);
    assert_eq!(page["items"].as_array().unwrap().len(), 1);
    assert_eq!(page["items"][0]["id"], note4_id);
    {
        let projections = storage.query_projections.lock().await;
        let projection = projections
            .last()
            .and_then(|projection| projection.as_ref())
            .expect("typed query pushes a projection");
        assert_eq!(projection, &vec!["owner".to_string(), "title".to_string()]);
    }

    let (status, body) = send(
        &app,
        &member,
        Method::POST,
        "/api/entities/note/query",
        Some(json!({
            "filters": [{"field": "status", "op": "eq", "value": "draft"}]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
    assert_eq!(body["error"]["code"], "FORBIDDEN");

    let (status, _) = send(
        &app,
        &admin,
        Method::POST,
        "/api/entities/note/query",
        Some(json!({
            "sort": [{"field": "secret", "direction": "asc"}]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    // Write field allowlists and record conditions on update/delete.
    let (status, body) = send(
        &app,
        &member,
        Method::PATCH,
        &format!("/api/entities/note/{note2_id}"),
        Some(json!({"version": 1, "fields": {"title": "Hijack"}})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");

    let (status, body) = send(
        &app,
        &member,
        Method::PATCH,
        &format!("/api/entities/note/{note1_id}"),
        Some(json!({"version": 1, "fields": {"secret": "leak"}})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");

    let (status, updated) = send(
        &app,
        &member,
        Method::PATCH,
        &format!("/api/entities/note/{note1_id}"),
        Some(json!({"version": 1, "fields": {"title": "Updated Member Note"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{updated}");
    assert_eq!(updated["version"], 2);
    assert_eq!(updated["fields"]["title"], "Updated Member Note");
    assert!(updated["fields"].get("status").is_none());
    assert_eq!(updated["computed"]["owner_label"], "Member");

    let (status, _) = send(
        &app,
        &admin,
        Method::PATCH,
        &format!("/api/entities/note/{note2_id}"),
        Some(json!({"version": 1, "fields": {"title": "Admin Updated"}})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, body) = send(
        &app,
        &member,
        Method::POST,
        "/api/entities/note",
        Some(json!({"fields": {"title": "Sneaky", "secret": "x"}})),
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");

    let (status, created) = send(
        &app,
        &member,
        Method::POST,
        "/api/entities/note",
        Some(json!({
            "fields": {"title": "Member Created", "owner": member, "status": "draft"}
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert!(created["fields"].get("status").is_none());
    assert_eq!(created["computed"]["owner_label"], "Member");

    let (status, body) = send(
        &app,
        &member,
        Method::DELETE,
        &format!("/api/entities/note/{note1_id}?version=2"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::FORBIDDEN, "{body}");

    let (status, body) = send(
        &app,
        &admin,
        Method::DELETE,
        &format!("/api/entities/note/{note3_id}?version=1"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
    let (status, _) = send(
        &app,
        &admin,
        Method::GET,
        &format!("/api/entities/note/{note3_id}"),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
