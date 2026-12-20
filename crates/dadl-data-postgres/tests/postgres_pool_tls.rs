use dadl_data::{
    ApplyOptions, DataError, DataValue, NewRecord, NewWorkflowAuditEntry, PageRequest, Query,
    SchemaPlanner, StoragePort,
};
use dadl_data_postgres::{PostgresOptions, PostgresStorage, PostgresTlsMode};
use dadl_model::{ApplicationMeta, ApplicationModel, EntityModel, FieldModel, FieldType};
use std::collections::BTreeMap;
use tokio_postgres::NoTls;
use uuid::Uuid;

fn test_database_url() -> Option<String> {
    match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => Some(value),
        _ => {
            eprintln!("skipping postgres pool/TLS test: DADL_TEST_DATABASE_URL is not set");
            None
        }
    }
}

fn with_application_name(url: &str, application_name: &str) -> String {
    let separator = if url.contains('?') { '&' } else { '?' };
    format!("{url}{separator}application_name={application_name}")
}

fn note_model(app_id: &str) -> ApplicationModel {
    let mut title = FieldModel::new("field:note.title", FieldType::String);
    title.required = true;
    let note = EntityModel {
        id: "entity:note".to_string(),
        fields: BTreeMap::from([("title".to_string(), title)]),
    };
    ApplicationModel {
        version: 1,
        application: ApplicationMeta {
            id: app_id.to_string(),
            name: "Pool Test".to_string(),
        },
        entities: BTreeMap::from([("note".to_string(), note)]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    }
}

async fn setup_note_schema(storage: &mut PostgresStorage, app_id: &str) {
    let plan = SchemaPlanner::plan(None, &note_model(app_id));
    storage
        .apply_schema_plan(plan, ApplyOptions::default())
        .await
        .expect("apply note schema");
}

async fn raw_client(url: &str) -> tokio_postgres::Client {
    let (client, connection) = tokio_postgres::connect(url, NoTls)
        .await
        .expect("raw postgres connection");
    tokio::spawn(async move {
        let _ = connection.await;
    });
    client
}

async fn note_count(storage: &mut PostgresStorage) -> usize {
    storage
        .query("note", &Query::new(PageRequest::new(100, 0)))
        .await
        .expect("query notes")
        .total
}

#[tokio::test]
async fn pooled_transaction_pins_and_releases_connection() {
    let Some(url) = test_database_url() else {
        return;
    };
    let app_id = format!("pool-tx-{}", Uuid::new_v4().simple());
    let options = PostgresOptions {
        pool_size: 1,
        connect_timeout_seconds: 5,
        connect_retries: 0,
        ..Default::default()
    };
    let mut storage = PostgresStorage::connect_with_options(&url, &app_id, options)
        .await
        .expect("connect pooled storage");
    setup_note_schema(&mut storage, &app_id).await;

    let outside_transaction = storage
        .insert(
            "note",
            NewRecord::new(BTreeMap::from([(
                "title".to_string(),
                DataValue::String("outside".to_string()),
            )])),
        )
        .await
        .expect_err("mutation outside transaction must fail");
    assert!(matches!(
        outside_transaction,
        DataError::AdapterFailure { .. }
    ));

    storage
        .begin_transaction()
        .await
        .expect("begin rollback transaction");
    storage
        .insert(
            "note",
            NewRecord::new(BTreeMap::from([(
                "title".to_string(),
                DataValue::String("rolled back".to_string()),
            )])),
        )
        .await
        .expect("insert in transaction");
    assert_eq!(
        note_count(&mut storage).await,
        1,
        "transaction should read its pinned connection"
    );
    storage.rollback_transaction().await.expect("rollback");
    assert_eq!(note_count(&mut storage).await, 0);

    storage
        .begin_transaction()
        .await
        .expect("begin commit transaction");
    storage
        .insert(
            "note",
            NewRecord::new(BTreeMap::from([(
                "title".to_string(),
                DataValue::String("committed".to_string()),
            )])),
        )
        .await
        .expect("insert in transaction");
    storage.commit_transaction().await.expect("commit");
    assert_eq!(note_count(&mut storage).await, 1);

    storage
        .begin_transaction()
        .await
        .expect("begin outer transaction");
    let error = storage
        .begin_transaction()
        .await
        .expect_err("nested begin must fail");
    assert!(matches!(error, DataError::UnsupportedCapability { .. }));
    storage
        .rollback_transaction()
        .await
        .expect("rollback outer tx");
}

#[tokio::test]
async fn workflow_audit_is_transactional_and_paged_in_postgres() {
    let Some(url) = test_database_url() else {
        return;
    };
    let app_id = format!("pool-audit-{}", Uuid::new_v4().simple());
    let mut storage = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres storage");
    setup_note_schema(&mut storage, &app_id).await;

    storage.begin_transaction().await.unwrap();
    let rolled_back = storage
        .insert(
            "note",
            NewRecord::new(BTreeMap::from([(
                "title".to_string(),
                DataValue::String("rolled back".to_string()),
            )])),
        )
        .await
        .unwrap();
    storage
        .append_workflow_audit(NewWorkflowAuditEntry {
            entity: "note".to_string(),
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
    let actor_id = Uuid::new_v4();
    let committed = storage
        .insert(
            "note",
            NewRecord::new(BTreeMap::from([(
                "title".to_string(),
                DataValue::String("committed".to_string()),
            )])),
        )
        .await
        .unwrap();
    let first = storage
        .append_workflow_audit(NewWorkflowAuditEntry {
            entity: "note".to_string(),
            record_id: committed.id,
            from_state: "open".to_string(),
            to_state: "in_progress".to_string(),
            actor_id: Some(actor_id),
            actor_role: Some("admin".to_string()),
        })
        .await
        .unwrap();
    let second = storage
        .append_workflow_audit(NewWorkflowAuditEntry {
            entity: "note".to_string(),
            record_id: committed.id,
            from_state: "in_progress".to_string(),
            to_state: "done".to_string(),
            actor_id: Some(actor_id),
            actor_role: Some("admin".to_string()),
        })
        .await
        .unwrap();
    assert!(second.id > first.id);
    storage.commit_transaction().await.unwrap();

    let page = storage
        .workflow_history("note", committed.id, PageRequest::new(1, 1))
        .await
        .unwrap();
    assert_eq!(page.total, 2);
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].from_state, "in_progress");
    assert_eq!(page.items[0].to_state, "done");
    assert_eq!(page.items[0].actor_id, Some(actor_id));
    assert_eq!(page.items[0].actor_role.as_deref(), Some("admin"));
    assert!(!page.items[0].occurred_at.is_empty());

    let missing = storage
        .workflow_history("note", rolled_back.id, PageRequest::new(50, 0))
        .await
        .expect_err("rolled back record history must be missing");
    assert!(matches!(missing, DataError::NotFound { .. }));
    let committed_history = storage
        .workflow_history("note", committed.id, PageRequest::new(50, 0))
        .await
        .unwrap();
    assert_eq!(committed_history.total, 2);
    assert_eq!(committed_history.items[0].from_state, "open");
    assert_eq!(committed_history.items[0].to_state, "in_progress");
}

#[tokio::test]
async fn tls_required_fails_instead_of_plaintext_fallback_on_non_tls_server() {
    let Some(url) = test_database_url() else {
        return;
    };
    let admin = raw_client(&url).await;
    let ssl: String = admin
        .query_one("SHOW ssl", &[])
        .await
        .expect("read server ssl setting")
        .get(0);
    if ssl != "off" {
        eprintln!("skipping non-TLS server assertion: PostgreSQL ssl is `{ssl}`");
        return;
    }
    for tls in [PostgresTlsMode::Require, PostgresTlsMode::VerifyFull] {
        let app_id = format!("pool-tls-{}", Uuid::new_v4().simple());
        let options = PostgresOptions {
            pool_size: 1,
            connect_timeout_seconds: 2,
            connect_retries: 0,
            tls,
            ..Default::default()
        };
        let error = PostgresStorage::connect_with_options(&url, &app_id, options)
            .await
            .err()
            .expect("TLS mode must not fall back to plaintext");
        assert!(matches!(error, DataError::AdapterFailure { .. }));
    }
}

#[tokio::test]
async fn verify_full_tls_connects_with_ca_and_rejects_untrusted() {
    let Ok(url) = std::env::var("DADL_TEST_TLS_DATABASE_URL") else {
        eprintln!("skipping TLS verify-full test: DADL_TEST_TLS_DATABASE_URL is not set");
        return;
    };
    let Ok(ca_path) = std::env::var("DADL_TEST_TLS_CA_CERT") else {
        eprintln!("skipping TLS verify-full test: DADL_TEST_TLS_CA_CERT is not set");
        return;
    };
    if url.trim().is_empty() || ca_path.trim().is_empty() {
        eprintln!("skipping TLS verify-full test: TLS env variables are empty");
        return;
    }
    let app_id = format!("tls-verify-{}", Uuid::new_v4().simple());
    let verify_options = PostgresOptions {
        pool_size: 1,
        connect_timeout_seconds: 5,
        connect_retries: 0,
        tls: PostgresTlsMode::VerifyFull,
        ca_cert_path: Some(ca_path.into()),
    };
    let storage = PostgresStorage::connect_with_options(&url, &app_id, verify_options)
        .await
        .expect("verify-full connection with trusted CA must succeed");
    let state = storage
        .schema_state()
        .await
        .expect("schema state over verified TLS");
    assert!(state.active_model.is_none());

    let require_options = PostgresOptions {
        pool_size: 1,
        connect_timeout_seconds: 5,
        connect_retries: 0,
        tls: PostgresTlsMode::Require,
        ca_cert_path: None,
    };
    let require_storage =
        PostgresStorage::connect_with_options(&url, format!("{app_id}-require"), require_options)
            .await
            .expect("require TLS connection must succeed encrypted");
    assert!(require_storage.schema_state().await.is_ok());

    let untrusted_options = PostgresOptions {
        pool_size: 1,
        connect_timeout_seconds: 5,
        connect_retries: 0,
        tls: PostgresTlsMode::VerifyFull,
        ca_cert_path: None,
    };
    let error = PostgresStorage::connect_with_options(
        &url,
        format!("{app_id}-untrusted"),
        untrusted_options,
    )
    .await
    .err()
    .expect("verify-full without trusted CA must reject self-signed server");
    assert!(matches!(error, DataError::AdapterFailure { .. }));
}

#[tokio::test]
async fn pool_reconnects_after_backend_termination() {
    let Some(base_url) = test_database_url() else {
        return;
    };
    let application_name = format!("dadl_pool_{}", Uuid::new_v4().simple());
    let url = with_application_name(&base_url, &application_name);
    let app_id = format!("pool-reconnect-{}", Uuid::new_v4().simple());
    let options = PostgresOptions {
        pool_size: 1,
        connect_timeout_seconds: 5,
        connect_retries: 0,
        ..Default::default()
    };
    let mut storage = PostgresStorage::connect_with_options(&url, &app_id, options)
        .await
        .expect("connect pooled storage");
    setup_note_schema(&mut storage, &app_id).await;
    let _ = storage.schema_state().await.expect("initial schema state");

    let admin = raw_client(&base_url).await;
    let mut terminated = 0u64;
    for _ in 0..20 {
        let rows = admin
            .query(
                "SELECT pg_terminate_backend(pid)::text \
                 FROM pg_stat_activity \
                 WHERE application_name = $1::text AND pid <> pg_backend_pid()",
                &[&application_name],
            )
            .await
            .expect("terminate pooled backend");
        for row in rows {
            let did_terminate: String = row.get(0);
            if did_terminate == "true" {
                terminated += 1;
            }
        }
        if terminated > 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    assert!(
        terminated > 0,
        "expected to terminate at least one pooled backend"
    );

    for _ in 0..20 {
        let remaining: i64 = admin
            .query_one(
                "SELECT COUNT(*)::bigint FROM pg_stat_activity \
                 WHERE application_name = $1::text AND pid <> pg_backend_pid()",
                &[&application_name],
            )
            .await
            .expect("count remaining backends")
            .get(0);
        if remaining == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    storage
        .schema_state()
        .await
        .expect("adapter reconnects without recreation");
    storage
        .begin_transaction()
        .await
        .expect("begin after reconnect");
    let record = storage
        .insert(
            "note",
            NewRecord::new(BTreeMap::from([(
                "title".to_string(),
                DataValue::String("after reconnect".to_string()),
            )])),
        )
        .await
        .expect("insert after reconnect");
    storage
        .commit_transaction()
        .await
        .expect("commit after reconnect");
    assert_eq!(
        storage
            .get("note", record.id)
            .await
            .expect("get after reconnect")
            .expect("inserted note")
            .version,
        1
    );
    assert_eq!(note_count(&mut storage).await, 1);
}
