use dadl_data::{
    ApplyOptions, ChangeClass, ComparisonOperator, ConstraintKind, DataError, DataValue,
    FieldChange, Filter, NewRecord, PageRequest, Query, RecordPatch, SchemaChange,
    SchemaChangeKind, SchemaPlan, SchemaPlanner, Sort, StoragePort,
};
use dadl_data_postgres::PostgresStorage;
use dadl_model::{
    ApplicationMeta, ApplicationModel, DefaultValue, EntityModel, FieldModel, FieldType,
};
use serde_json::json;
use std::collections::BTreeMap;
use uuid::Uuid;

fn field(id: &str, field_type: FieldType) -> FieldModel {
    FieldModel::new(id, field_type)
}

fn entity(name: &str, fields: Vec<(&str, FieldModel)>) -> EntityModel {
    let fields = fields
        .into_iter()
        .map(|(field_name, model)| (field_name.to_string(), model))
        .collect();
    EntityModel {
        id: format!("entity:{name}"),
        fields,
    }
}

fn base_model(app_id: &str) -> ApplicationModel {
    let mut role_name = field("field:role.name", FieldType::String);
    role_name.required = true;

    let mut user_name = field("field:user.name", FieldType::String);
    user_name.required = true;
    let mut user_email = field("field:user.email", FieldType::Email);
    user_email.required = true;
    user_email.unique = true;
    let mut user_role = field("field:user.role", FieldType::Reference);
    user_role.target = Some("role".to_string());
    let mut user_status = field("field:user.status", FieldType::Enum);
    user_status.values = Some(vec!["active".to_string(), "inactive".to_string()]);
    user_status.default = Some(DefaultValue::String("active".to_string()));

    let mut issue_title = field("field:issue.title", FieldType::String);
    issue_title.required = true;
    let mut issue_priority = field("field:issue.priority", FieldType::Integer);
    issue_priority.default = Some(DefaultValue::Integer(1));
    let mut issue_assignee = field("field:issue.assignee", FieldType::Reference);
    issue_assignee.target = Some("user".to_string());

    let mut entities = BTreeMap::new();
    entities.insert(
        "role".to_string(),
        entity("role", vec![("name", role_name)]),
    );
    entities.insert(
        "user".to_string(),
        entity(
            "user",
            vec![
                ("name", user_name),
                ("email", user_email),
                ("role", user_role),
                ("status", user_status),
            ],
        ),
    );
    entities.insert(
        "issue".to_string(),
        entity(
            "issue",
            vec![
                ("title", issue_title),
                ("priority", issue_priority),
                ("assignee", issue_assignee),
            ],
        ),
    );
    ApplicationModel {
        version: 1,
        application: ApplicationMeta {
            id: app_id.to_string(),
            name: "Postgres Conformance".to_string(),
        },
        entities,
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    }
}

fn fields(entries: Vec<(&str, DataValue)>) -> BTreeMap<String, DataValue> {
    entries
        .into_iter()
        .map(|(name, value)| (name.to_string(), value))
        .collect()
}

async fn raw_client(url: &str) -> tokio_postgres::Client {
    let (client, connection) = tokio_postgres::connect(url, tokio_postgres::NoTls)
        .await
        .expect("raw postgres connection");
    tokio::spawn(async move {
        let _ = connection.await;
    });
    client
}

#[tokio::test]
async fn postgres_adapter_conformance() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres conformance: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("pt-{}", Uuid::new_v4().simple());
    let mut storage = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres adapter");
    let schema = storage.schema_name().to_string();
    let raw = raw_client(&url).await;

    let capabilities = storage.capabilities();
    assert!(capabilities.transactions);
    assert!(capabilities.transactional_ddl);
    assert!(capabilities.json_extension);
    assert!(capabilities.sort);
    assert!(capabilities.pagination);
    assert!(capabilities.optimistic_concurrency);
    assert!(
        capabilities
            .schema_change_classes
            .contains(&ChangeClass::Additive)
    );
    assert!(
        capabilities
            .schema_change_classes
            .contains(&ChangeClass::Destructive)
    );
    assert!(
        capabilities
            .schema_change_classes
            .contains(&ChangeClass::Backfill)
    );

    // `_dadl` bootstrap and isolation.
    let dadl_tables: Vec<String> = raw
        .query(
            "SELECT table_name::text FROM information_schema.tables \
             WHERE table_schema = '_dadl' ORDER BY table_name",
            &[],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get(0))
        .collect();
    assert_eq!(
        dadl_tables,
        vec![
            "applications",
            "model_versions",
            "rate_limits",
            "revoked_tokens",
            "schema_migrations",
            "schema_objects",
            "workflow_audit"
        ]
    );
    let registered_schema: String = raw
        .query_one(
            "SELECT schema_name::text FROM _dadl.applications WHERE app_id = $1::text",
            &[&app_id],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(registered_schema, schema);

    // Initial schema plan + DDL mapping.
    let initial = SchemaPlan::initial(base_model(&app_id));
    let record = storage
        .apply_schema_plan(initial, ApplyOptions::default())
        .await
        .unwrap();
    assert_eq!(record.status, dadl_data::MigrationStatus::Applied);
    assert_eq!(record.plan_hash.len(), 64);

    let columns: Vec<(String, String)> = raw
        .query(
            "SELECT column_name::text, data_type::text FROM information_schema.columns \
             WHERE table_schema = $1::text AND table_name = 'issue' ORDER BY column_name",
            &[&schema],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.get(0), row.get(1)))
        .collect();
    let column_map: BTreeMap<String, String> = columns.into_iter().collect();
    assert_eq!(column_map.get("_id").map(String::as_str), Some("uuid"));
    assert_eq!(
        column_map.get("_version").map(String::as_str),
        Some("bigint")
    );
    assert_eq!(column_map.get("_extra").map(String::as_str), Some("jsonb"));
    assert_eq!(column_map.get("title").map(String::as_str), Some("text"));
    assert_eq!(
        column_map.get("priority").map(String::as_str),
        Some("bigint")
    );
    assert_eq!(column_map.get("assignee").map(String::as_str), Some("uuid"));

    let fk_restrict: String = raw
        .query_one(
            "SELECT confdeltype::text FROM pg_constraint c \
             JOIN pg_class t ON t.oid = c.conrelid \
             JOIN pg_namespace n ON n.oid = t.relnamespace \
             WHERE n.nspname = $1::text AND t.relname = 'issue' AND c.contype = 'f'",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(fk_restrict, "r");
    let check_count: i64 = raw
        .query_one(
            "SELECT count(*) FROM pg_constraint c \
             JOIN pg_class t ON t.oid = c.conrelid \
             JOIN pg_namespace n ON n.oid = t.relnamespace \
             WHERE n.nspname = $1::text AND t.relname = 'user' AND c.contype = 'c'",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert!(check_count >= 1);

    let logical_mappings: Vec<(String, String)> = raw
        .query(
            "SELECT logical_id::text, physical_name::text FROM _dadl.schema_objects \
             WHERE app_id = $1::text AND dropped_version IS NULL ORDER BY logical_id",
            &[&app_id],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.get(0), row.get(1)))
        .collect();
    assert!(logical_mappings.contains(&("entity:issue".to_string(), "issue".to_string())));
    assert!(logical_mappings.contains(&("field:issue.title".to_string(), "title".to_string())));

    // CRUD, defaults, transaction commit/rollback, outside-transaction failure.
    let outside_error = storage
        .insert(
            "role",
            NewRecord::new(fields(vec![(
                "name",
                DataValue::String("Nope".to_string()),
            )])),
        )
        .await
        .unwrap_err();
    assert!(matches!(outside_error, DataError::AdapterFailure { .. }));

    storage.begin_transaction().await.unwrap();
    let admin = storage
        .insert(
            "role",
            NewRecord::new(fields(vec![(
                "name",
                DataValue::String("Admin".to_string()),
            )])),
        )
        .await
        .unwrap();
    let alice = storage
        .insert(
            "user",
            NewRecord::new(fields(vec![
                ("name", DataValue::String("Alice".to_string())),
                ("email", DataValue::String("alice@example.com".to_string())),
                ("role", DataValue::Uuid(admin.id)),
            ])),
        )
        .await
        .unwrap();
    let issue = storage
        .insert(
            "issue",
            NewRecord::new(fields(vec![(
                "title",
                DataValue::String("First".to_string()),
            )]))
            .with_extra(json!({"source": "import"})),
        )
        .await
        .unwrap();
    assert_eq!(
        alice.fields.get("status"),
        Some(&DataValue::String("active".to_string()))
    );
    assert_eq!(issue.fields.get("priority"), Some(&DataValue::Integer(1)));
    assert_eq!(issue.extra, json!({"source": "import"}));
    storage.commit_transaction().await.unwrap();

    storage.begin_transaction().await.unwrap();
    storage
        .insert(
            "role",
            NewRecord::new(fields(vec![(
                "name",
                DataValue::String("Temp".to_string()),
            )])),
        )
        .await
        .unwrap();
    storage.rollback_transaction().await.unwrap();
    let roles = storage
        .query("role", &Query::new(PageRequest::new(10, 0)))
        .await
        .unwrap();
    assert_eq!(roles.total, 1);

    // Optimistic concurrency + extra/version increments.
    storage.begin_transaction().await.unwrap();
    let updated = storage
        .update(
            "role",
            admin.id,
            1,
            RecordPatch::new(fields(vec![(
                "name",
                DataValue::String("Owner".to_string()),
            )])),
        )
        .await
        .unwrap();
    assert_eq!(updated.version, 2);
    storage.commit_transaction().await.unwrap();

    storage.begin_transaction().await.unwrap();
    let stale = storage
        .update(
            "role",
            admin.id,
            1,
            RecordPatch::new(fields(vec![(
                "name",
                DataValue::String("Stale".to_string()),
            )])),
        )
        .await
        .unwrap_err();
    assert!(matches!(stale, DataError::ConcurrencyConflict { .. }));
    storage.rollback_transaction().await.unwrap();
    let stored_role = storage.get("role", admin.id).await.unwrap().unwrap();
    assert_eq!(stored_role.version, 2);
    assert_eq!(
        stored_role.fields.get("name"),
        Some(&DataValue::String("Owner".to_string()))
    );

    // Local validation: required, type, enum.
    storage.begin_transaction().await.unwrap();
    let missing_name = storage
        .insert(
            "user",
            NewRecord::new(fields(vec![(
                "email",
                DataValue::String("noname@example.com".to_string()),
            )])),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        missing_name,
        DataError::ConstraintViolation {
            kind: ConstraintKind::NotNull,
            ..
        }
    ));
    let wrong_type = storage
        .insert(
            "issue",
            NewRecord::new(fields(vec![
                ("title", DataValue::String("Bad".to_string())),
                ("priority", DataValue::String("high".to_string())),
            ])),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        wrong_type,
        DataError::ConstraintViolation {
            kind: ConstraintKind::Check,
            ..
        }
    ));
    let bad_enum = storage
        .insert(
            "user",
            NewRecord::new(fields(vec![
                ("name", DataValue::String("Bob".to_string())),
                ("email", DataValue::String("bob@example.com".to_string())),
                ("status", DataValue::String("blocked".to_string())),
            ])),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        bad_enum,
        DataError::ConstraintViolation {
            kind: ConstraintKind::Check,
            ..
        }
    ));
    storage.rollback_transaction().await.unwrap();

    // PostgreSQL constraint mapping: unique, FK, delete restrict.
    storage.begin_transaction().await.unwrap();
    let duplicate = storage
        .insert(
            "user",
            NewRecord::new(fields(vec![
                ("name", DataValue::String("Alice 2".to_string())),
                ("email", DataValue::String("alice@example.com".to_string())),
            ])),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        duplicate,
        DataError::ConstraintViolation {
            kind: ConstraintKind::Unique,
            ..
        }
    ));
    storage.rollback_transaction().await.unwrap();

    storage.begin_transaction().await.unwrap();
    let missing_ref = storage
        .insert(
            "user",
            NewRecord::new(fields(vec![
                ("name", DataValue::String("Ghost".to_string())),
                ("email", DataValue::String("ghost@example.com".to_string())),
                ("role", DataValue::Uuid(Uuid::new_v4())),
            ])),
        )
        .await
        .unwrap_err();
    assert!(matches!(
        missing_ref,
        DataError::ConstraintViolation {
            kind: ConstraintKind::ForeignKey,
            ..
        }
    ));
    storage.rollback_transaction().await.unwrap();

    storage.begin_transaction().await.unwrap();
    let delete_blocked = storage.delete("role", admin.id, 2).await.unwrap_err();
    assert!(matches!(
        delete_blocked,
        DataError::ConstraintViolation {
            kind: ConstraintKind::ForeignKey,
            ..
        }
    ));
    storage.rollback_transaction().await.unwrap();

    // Unknown entity/field.
    storage.begin_transaction().await.unwrap();
    let unknown_entity = storage
        .insert("ghost", NewRecord::new(BTreeMap::new()))
        .await
        .unwrap_err();
    assert!(matches!(
        unknown_entity,
        DataError::NotFound { id: None, .. }
    ));
    let unknown_field = storage
        .insert(
            "role",
            NewRecord::new(fields(vec![
                ("name", DataValue::String("X".to_string())),
                ("ghost", DataValue::String("x".to_string())),
            ])),
        )
        .await
        .unwrap_err();
    assert!(matches!(unknown_field, DataError::SchemaConflict { .. }));
    storage.rollback_transaction().await.unwrap();

    // Queries.
    storage.begin_transaction().await.unwrap();
    for (title, priority) in [("b", 2), ("c", 1), ("a", 1)] {
        storage
            .insert(
                "issue",
                NewRecord::new(fields(vec![
                    ("title", DataValue::String(title.to_string())),
                    ("priority", DataValue::Integer(priority)),
                ])),
            )
            .await
            .unwrap();
    }
    storage.commit_transaction().await.unwrap();

    let query = Query::new(PageRequest::new(2, 0))
        .with_filter(Filter::And(vec![
            Filter::Compare {
                field: "priority".to_string(),
                operator: ComparisonOperator::Gte,
                value: DataValue::Integer(1),
            },
            Filter::In {
                field: "title".to_string(),
                values: vec![
                    DataValue::String("a".to_string()),
                    DataValue::String("b".to_string()),
                    DataValue::String("c".to_string()),
                ],
            },
            Filter::IsNull {
                field: "assignee".to_string(),
                is_null: true,
            },
        ]))
        .with_sort(vec![Sort::asc("priority"), Sort::asc("title")]);
    let page = storage.query("issue", &query).await.unwrap();
    assert_eq!(page.total, 3);
    assert_eq!(page.limit, 2);
    assert_eq!(page.offset, 0);
    let titles: Vec<&str> = page
        .items
        .iter()
        .map(|record| match record.fields.get("title") {
            Some(DataValue::String(value)) => value.as_str(),
            _ => panic!("title missing"),
        })
        .collect();
    assert_eq!(titles, vec!["a", "c"]);

    let second_page = storage
        .query(
            "issue",
            &Query::new(PageRequest::new(2, 2))
                .with_filter(Filter::Compare {
                    field: "priority".to_string(),
                    operator: ComparisonOperator::Gte,
                    value: DataValue::Integer(1),
                })
                .with_sort(vec![Sort::asc("priority"), Sort::asc("title")]),
        )
        .await
        .unwrap();
    assert_eq!(second_page.total, 4);
    assert_eq!(second_page.items.len(), 2);

    for invalid in [
        Query::new(PageRequest::new(10, 0)).with_filter(Filter::Compare {
            field: "ghost".to_string(),
            operator: ComparisonOperator::Eq,
            value: DataValue::String("x".to_string()),
        }),
        Query::new(PageRequest::new(0, 0)),
        Query::new(PageRequest::new(PageRequest::MAX_LIMIT + 1, 0)),
        Query::new(PageRequest::new(10, 0)).with_filter(Filter::Compare {
            field: "priority".to_string(),
            operator: ComparisonOperator::Eq,
            value: DataValue::String("one".to_string()),
        }),
        Query::new(PageRequest::new(10, 0)).with_sort(vec![Sort::asc("ghost")]),
    ] {
        let error = storage.query("issue", &invalid).await.unwrap_err();
        assert!(matches!(error, DataError::InvalidQuery { .. }));
    }
    assert!(matches!(
        storage
            .query("ghost", &Query::new(PageRequest::new(10, 0)))
            .await,
        Err(DataError::InvalidQuery { .. })
    ));

    // Additive schema plan v2.
    let mut target_v2 = base_model(&app_id);
    target_v2.version = 2;
    let mut severity = field("field:issue.severity", FieldType::String);
    severity.default = Some(DefaultValue::String("normal".to_string()));
    target_v2
        .entities
        .get_mut("issue")
        .unwrap()
        .fields
        .insert("severity".to_string(), severity);
    let plan_v2 = SchemaPlan::new(
        Some(1),
        2,
        vec![SchemaChange::new(
            ChangeClass::Additive,
            SchemaChangeKind::AddField {
                entity: "issue".to_string(),
                field: "severity".to_string(),
            },
        )],
        target_v2,
    );
    let migration_v2 = storage
        .apply_schema_plan(plan_v2, ApplyOptions::default())
        .await
        .unwrap();
    assert_eq!(migration_v2.status, dadl_data::MigrationStatus::Applied);
    let stored_issue = storage.get("issue", issue.id).await.unwrap().unwrap();
    assert_eq!(
        stored_issue.fields.get("severity"),
        Some(&DataValue::String("normal".to_string()))
    );
    let state = storage.schema_state().await.unwrap();
    assert_eq!(state.active_model.as_ref().unwrap().version, 2);
    assert_eq!(state.migrations.len(), 2);

    // Destructive v3 blocked then applied with opt-in.
    let mut target_v3 = base_model(&app_id);
    target_v3.version = 3;
    target_v3
        .entities
        .get_mut("issue")
        .unwrap()
        .fields
        .remove("priority");
    let plan_v3 = SchemaPlan::new(
        Some(2),
        3,
        vec![SchemaChange::new(
            ChangeClass::Destructive,
            SchemaChangeKind::DropField {
                entity: "issue".to_string(),
                field: "priority".to_string(),
            },
        )],
        target_v3,
    );
    let blocked = storage
        .apply_schema_plan(plan_v3.clone(), ApplyOptions::default())
        .await
        .unwrap_err();
    assert!(matches!(blocked, DataError::MigrationRequired { .. }));
    let state = storage.schema_state().await.unwrap();
    assert_eq!(state.active_model.as_ref().unwrap().version, 2);
    assert_eq!(
        state.migrations.last().unwrap().status,
        dadl_data::MigrationStatus::Failed
    );
    let priority_column_count: i64 = raw
        .query_one(
            "SELECT count(*) FROM information_schema.columns \
             WHERE table_schema = $1::text AND table_name = 'issue' AND column_name = 'priority'",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(priority_column_count, 1);

    storage
        .apply_schema_plan(
            plan_v3,
            ApplyOptions {
                allow_destructive: true,
            },
        )
        .await
        .unwrap();
    let state = storage.schema_state().await.unwrap();
    assert_eq!(state.active_model.as_ref().unwrap().version, 3);
    let priority_column_count: i64 = raw
        .query_one(
            "SELECT count(*) FROM information_schema.columns \
             WHERE table_schema = $1::text AND table_name = 'issue' AND column_name = 'priority'",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(priority_column_count, 0);

    // Backfill unsupported, version mismatch, open transaction conflict.
    let mut target_v4 = base_model(&app_id);
    target_v4.version = 4;
    let mut notes = field("field:issue.notes", FieldType::Text);
    notes.required = true;
    target_v4
        .entities
        .get_mut("issue")
        .unwrap()
        .fields
        .insert("notes".to_string(), notes);
    let backfill_plan = SchemaPlan::new(
        Some(3),
        4,
        vec![SchemaChange::new(
            ChangeClass::Backfill,
            SchemaChangeKind::AddField {
                entity: "issue".to_string(),
                field: "notes".to_string(),
            },
        )],
        target_v4.clone(),
    );
    let error = storage
        .apply_schema_plan(backfill_plan, ApplyOptions::default())
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        DataError::ConstraintViolation {
            kind: ConstraintKind::NotNull,
            ..
        }
    ));
    let state = storage.schema_state().await.unwrap();
    assert_eq!(state.active_model.as_ref().unwrap().version, 3);

    let mismatch_plan = SchemaPlan::new(
        Some(99),
        4,
        vec![SchemaChange::new(
            ChangeClass::Additive,
            SchemaChangeKind::AddField {
                entity: "issue".to_string(),
                field: "notes".to_string(),
            },
        )],
        target_v4,
    );
    let error = storage
        .apply_schema_plan(mismatch_plan, ApplyOptions::default())
        .await
        .unwrap_err();
    assert!(matches!(error, DataError::MigrationRequired { .. }));
    let state = storage.schema_state().await.unwrap();
    assert_eq!(state.active_model.as_ref().unwrap().version, 3);
    assert!(
        state
            .migrations
            .iter()
            .any(|migration| migration.status == dadl_data::MigrationStatus::Failed)
    );

    storage.begin_transaction().await.unwrap();
    let open_tx_plan = SchemaPlan::initial(base_model(&app_id));
    let error = storage
        .apply_schema_plan(open_tx_plan, ApplyOptions::default())
        .await
        .unwrap_err();
    assert!(matches!(error, DataError::SchemaConflict { .. }));
    storage.rollback_transaction().await.unwrap();
}

fn planner_model(app_id: &str, version: u32) -> ApplicationModel {
    let mut title = field("field:issue_title", FieldType::String);
    title.required = true;
    let mut code = field("field:issue_code", FieldType::String);
    code.required = true;
    code.default = Some(DefaultValue::String("X".to_string()));
    let mut body = field("field:note_body", FieldType::Text);
    body.required = true;

    let mut entities = BTreeMap::new();
    entities.insert(
        "issue".to_string(),
        entity("issue-core", vec![("title", title), ("code", code)]),
    );
    entities.insert(
        "note".to_string(),
        entity("note-core", vec![("body", body)]),
    );
    ApplicationModel {
        version,
        application: ApplicationMeta {
            id: app_id.to_string(),
            name: "Planner Postgres".to_string(),
        },
        entities,
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    }
}

#[tokio::test]
async fn postgres_reference_columns_have_indexes() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres reference index test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("idx-{}", Uuid::new_v4().simple());
    let mut storage = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres adapter");
    let schema = storage.schema_name().to_string();
    let raw = raw_client(&url).await;

    let role_ref = {
        let mut role = field("field:user_role", FieldType::Reference);
        role.target = Some("role".to_string());
        role
    };
    let mut v1 = ApplicationModel {
        version: 1,
        application: ApplicationMeta {
            id: app_id.clone(),
            name: "Reference Index Test".to_string(),
        },
        entities: BTreeMap::from([
            (
                "role".to_string(),
                entity(
                    "role-core",
                    vec![("name", field("field:role_name", FieldType::String))],
                ),
            ),
            (
                "user".to_string(),
                entity("user-core", vec![("role", role_ref.clone())]),
            ),
        ]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    };
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &v1), ApplyOptions::default())
        .await
        .unwrap();

    let index_defs: Vec<String> = raw
        .query(
            "SELECT indexdef::text FROM pg_indexes \
             WHERE schemaname = $1::text AND tablename = 'user'",
            &[&schema],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get(0))
        .collect();
    assert!(
        index_defs
            .iter()
            .any(|definition| definition.contains("(role)") || definition.contains("(\"role\")")),
        "expected reference index on user.role, got {index_defs:?}"
    );

    // Adding a reference field in v2 also creates its index.
    v1.version = 2;
    let backup_role = {
        let mut field_model = field("field:user_backup_role", FieldType::Reference);
        field_model.target = Some("role".to_string());
        field_model
    };
    v1.entities
        .get_mut("user")
        .unwrap()
        .fields
        .insert("backup_role".to_string(), backup_role);
    let plan_v2 = SchemaPlanner::plan(
        Some(&{
            let mut previous = v1.clone();
            previous.version = 1;
            previous
                .entities
                .get_mut("user")
                .unwrap()
                .fields
                .remove("backup_role");
            previous
        }),
        &v1,
    );
    storage
        .apply_schema_plan(plan_v2, ApplyOptions::default())
        .await
        .unwrap();
    let index_defs: Vec<String> = raw
        .query(
            "SELECT indexdef::text FROM pg_indexes \
             WHERE schemaname = $1::text AND tablename = 'user'",
            &[&schema],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get(0))
        .collect();
    assert!(
        index_defs
            .iter()
            .any(|definition| definition.contains("backup_role")),
        "expected reference index on user.backup_role, got {index_defs:?}"
    );
}

#[tokio::test]
async fn postgres_schema_planner_conformance() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres planner conformance: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("pl-{}", Uuid::new_v4().simple());
    let mut storage = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres adapter");
    let schema = storage.schema_name().to_string();
    let raw = raw_client(&url).await;

    let v1 = planner_model(&app_id, 1);
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &v1), ApplyOptions::default())
        .await
        .unwrap();
    storage.begin_transaction().await.unwrap();
    let issue = storage
        .insert(
            "issue",
            NewRecord::new(fields(vec![(
                "title",
                DataValue::String("First".to_string()),
            )])),
        )
        .await
        .unwrap();
    assert_eq!(
        issue.fields.get("code"),
        Some(&DataValue::String("X".to_string()))
    );
    storage.commit_transaction().await.unwrap();

    let mut v2 = v1.clone();
    v2.version = 2;
    let issue_entity = v2.entities.remove("issue").unwrap();
    v2.entities.insert("work_item".to_string(), issue_entity);
    let work_item = v2.entities.get_mut("work_item").unwrap();
    let title = work_item.fields.remove("title").unwrap();
    work_item.fields.insert("summary".to_string(), title);
    let code = work_item.fields.get_mut("code").unwrap();
    code.required = false;
    code.default = Some(DefaultValue::String("Y".to_string()));
    let mut extra = field("field:extra", FieldType::String);
    extra.default = Some(DefaultValue::String("n".to_string()));
    work_item.fields.insert("extra".to_string(), extra);

    let plan_v2 = SchemaPlanner::plan(Some(&v1), &v2);
    assert!(
        plan_v2
            .changes
            .iter()
            .all(|change| change.class == ChangeClass::Additive)
    );
    let migration = storage
        .apply_schema_plan(plan_v2, ApplyOptions::default())
        .await
        .unwrap();
    assert_eq!(migration.status, dadl_data::MigrationStatus::Applied);
    let state = storage.schema_state().await.unwrap();
    assert_eq!(state.active_model.as_ref().unwrap().version, 2);

    let old_table_count: i64 = raw
        .query_one(
            "SELECT count(*) FROM information_schema.tables \
             WHERE table_schema = $1::text AND table_name = 'issue'",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(old_table_count, 0);
    let new_columns: Vec<String> = raw
        .query(
            "SELECT column_name::text FROM information_schema.columns \
             WHERE table_schema = $1::text AND table_name = 'work_item' ORDER BY column_name",
            &[&schema],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get(0))
        .collect();
    assert!(new_columns.contains(&"summary".to_string()));
    assert!(!new_columns.contains(&"title".to_string()));
    assert!(new_columns.contains(&"extra".to_string()));

    let object_rows: Vec<(String, String)> = raw
        .query(
            "SELECT logical_id::text, physical_name::text FROM _dadl.schema_objects \
             WHERE app_id = $1::text AND dropped_version IS NULL \
             AND logical_id IN ('entity:issue-core', 'field:issue_title') ORDER BY logical_id",
            &[&app_id],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.get(0), row.get(1)))
        .collect();
    assert_eq!(
        object_rows,
        vec![
            ("entity:issue-core".to_string(), "work_item".to_string()),
            ("field:issue_title".to_string(), "summary".to_string()),
        ]
    );

    let page = storage
        .query("work_item", &Query::new(PageRequest::new(10, 0)))
        .await
        .unwrap();
    assert_eq!(page.total, 1);
    let migrated = &page.items[0];
    assert_eq!(
        migrated.fields.get("summary"),
        Some(&DataValue::String("First".to_string()))
    );
    assert_eq!(
        migrated.fields.get("code"),
        Some(&DataValue::String("X".to_string()))
    );
    assert_eq!(
        migrated.fields.get("extra"),
        Some(&DataValue::String("n".to_string()))
    );

    storage.begin_transaction().await.unwrap();
    let second = storage
        .insert(
            "work_item",
            NewRecord::new(fields(vec![(
                "summary",
                DataValue::String("Second".to_string()),
            )])),
        )
        .await
        .unwrap();
    assert_eq!(
        second.fields.get("code"),
        Some(&DataValue::String("Y".to_string()))
    );
    assert_eq!(
        second.fields.get("extra"),
        Some(&DataValue::String("n".to_string()))
    );
    storage.commit_transaction().await.unwrap();

    // Destructive type alteration via planner requires opt-in.
    let mut v3 = v2.clone();
    v3.version = 3;
    let extra_field = v3
        .entities
        .get_mut("work_item")
        .unwrap()
        .fields
        .get_mut("extra")
        .unwrap();
    extra_field.field_type = FieldType::Integer;
    extra_field.default = None;
    let plan_v3 = SchemaPlanner::plan(Some(&v2), &v3);
    assert!(plan_v3.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (
            SchemaChangeKind::AlterField {
                field,
                change: FieldChange::Type { .. },
                ..
            },
            ChangeClass::Destructive
        ) if field == "extra"
    )));
    let blocked = storage
        .apply_schema_plan(plan_v3.clone(), ApplyOptions::default())
        .await
        .unwrap_err();
    assert!(matches!(blocked, DataError::MigrationRequired { .. }));
    storage
        .apply_schema_plan(
            plan_v3,
            ApplyOptions {
                allow_destructive: true,
            },
        )
        .await
        .unwrap();
    let state = storage.schema_state().await.unwrap();
    assert_eq!(state.active_model.as_ref().unwrap().version, 3);
    let stored = storage.get("work_item", issue.id).await.unwrap().unwrap();
    assert_eq!(stored.fields.get("extra"), Some(&DataValue::Null));
    let extra_type: String = raw
        .query_one(
            "SELECT data_type::text FROM information_schema.columns \
             WHERE table_schema = $1::text AND table_name = 'work_item' AND column_name = 'extra'",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(extra_type, "bigint");
}

#[tokio::test]
async fn postgres_computed_field_policy() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres computed field test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("cf-{}", Uuid::new_v4().simple());
    let mut storage = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres adapter");
    let schema = storage.schema_name().to_string();
    let raw = raw_client(&url).await;

    let mut price = field("field:order.price", FieldType::Decimal);
    price.required = true;
    let mut quantity = field("field:order.quantity", FieldType::Integer);
    quantity.required = true;
    let mut subtotal = field("field:order.subtotal", FieldType::Decimal);
    subtotal.computed = Some("price * quantity".to_string());
    let model = ApplicationModel {
        version: 1,
        application: ApplicationMeta {
            id: app_id.clone(),
            name: "Computed Postgres".to_string(),
        },
        entities: BTreeMap::from([(
            "order".to_string(),
            entity(
                "order",
                vec![
                    ("price", price),
                    ("quantity", quantity),
                    ("subtotal", subtotal),
                ],
            ),
        )]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    };
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
        .await
        .unwrap();

    let columns: Vec<String> = raw
        .query(
            "SELECT column_name::text FROM information_schema.columns \
             WHERE table_schema = $1::text AND table_name = 'order' ORDER BY column_name",
            &[&schema],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get(0))
        .collect();
    assert!(columns.contains(&"price".to_string()));
    assert!(columns.contains(&"quantity".to_string()));
    assert!(!columns.contains(&"subtotal".to_string()));
    let computed_mapping_count: i64 = raw
        .query_one(
            "SELECT count(*) FROM _dadl.schema_objects \
             WHERE app_id = $1::text AND logical_id = 'field:order.subtotal'",
            &[&app_id],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(computed_mapping_count, 0);

    storage.begin_transaction().await.unwrap();
    let record = storage
        .insert(
            "order",
            NewRecord::new(fields(vec![
                ("price", DataValue::Decimal("10.0".to_string())),
                ("quantity", DataValue::Integer(3)),
            ])),
        )
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();
    assert!(!record.fields.contains_key("subtotal"));
    assert_eq!(
        storage
            .query("order", &Query::new(PageRequest::new(10, 0)))
            .await
            .unwrap()
            .total,
        1
    );
    storage.begin_transaction().await.unwrap();
    let write_computed = storage
        .insert(
            "order",
            NewRecord::new(fields(vec![
                ("price", DataValue::Decimal("1.0".to_string())),
                ("quantity", DataValue::Integer(1)),
                ("subtotal", DataValue::Decimal("1.0".to_string())),
            ])),
        )
        .await
        .unwrap_err();
    assert!(matches!(write_computed, DataError::SchemaConflict { .. }));
    storage.rollback_transaction().await.unwrap();

    let filtered = storage
        .query(
            "order",
            &Query::new(PageRequest::new(10, 0)).with_filter(Filter::Compare {
                field: "subtotal".to_string(),
                operator: ComparisonOperator::Eq,
                value: DataValue::Decimal("30.0".to_string()),
            }),
        )
        .await
        .unwrap();
    assert_eq!(filtered.total, 1);
    assert_eq!(filtered.items[0].id, record.id);
    let sorted = storage
        .query(
            "order",
            &Query::new(PageRequest::new(10, 0)).with_sort(vec![Sort::asc("subtotal")]),
        )
        .await
        .unwrap();
    assert_eq!(sorted.total, 1);
    let invalid_literal = storage
        .query(
            "order",
            &Query::new(PageRequest::new(10, 0)).with_filter(Filter::Compare {
                field: "subtotal".to_string(),
                operator: ComparisonOperator::Eq,
                value: DataValue::String("thirty".to_string()),
            }),
        )
        .await
        .unwrap_err();
    assert!(matches!(invalid_literal, DataError::InvalidQuery { .. }));
}

fn backfill_model(app_id: &str, version: u32) -> ApplicationModel {
    let mut name = field("field:order.name", FieldType::String);
    name.required = true;
    let mut price = field("field:order.price", FieldType::Integer);
    price.required = true;
    let due = field("field:order.due", FieldType::Date);
    let mut status = field("field:order.status", FieldType::Enum);
    status.values = Some(vec!["open".to_string(), "done".to_string()]);
    status.default = Some(DefaultValue::String("open".to_string()));
    let note = field("field:order.note", FieldType::String);
    let mut owner = field("field:order.owner", FieldType::Reference);
    owner.target = Some("user".to_string());
    ApplicationModel {
        version,
        application: ApplicationMeta {
            id: app_id.to_string(),
            name: "Backfill Postgres".to_string(),
        },
        entities: BTreeMap::from([
            (
                "order".to_string(),
                entity(
                    "order-core",
                    vec![
                        ("name", name),
                        ("price", price),
                        ("due", due),
                        ("status", status),
                        ("note", note),
                        ("owner", owner),
                    ],
                ),
            ),
            (
                "user".to_string(),
                entity(
                    "user-core",
                    vec![("name", field("field:user.name", FieldType::String))],
                ),
            ),
            (
                "team".to_string(),
                entity(
                    "team-core",
                    vec![("name", field("field:team.name", FieldType::String))],
                ),
            ),
        ]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    }
}

fn backfill_target_v2(v1: &ApplicationModel) -> ApplicationModel {
    let mut target = v1.clone();
    target.version = 2;
    let order = target.entities.get_mut("order").unwrap();
    let mut code = field("field:order.code", FieldType::String);
    code.required = true;
    order.fields.insert("code".to_string(), code);
    order.fields.get_mut("price").unwrap().field_type = FieldType::Decimal;
    order.fields.get_mut("due").unwrap().field_type = FieldType::Datetime;
    let note = order.fields.get_mut("note").unwrap();
    note.required = true;
    note.default = Some(DefaultValue::String("default-note".to_string()));
    order.fields.get_mut("name").unwrap().unique = true;
    order.fields.get_mut("status").unwrap().values = Some(vec![
        "open".to_string(),
        "done".to_string(),
        "archived".to_string(),
    ]);
    order.fields.get_mut("owner").unwrap().target = Some("team".to_string());
    target
}

#[tokio::test]
async fn postgres_backfill_transformations() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres backfill test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("bf-{}", Uuid::new_v4().simple());
    let mut storage = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres adapter");
    let schema = storage.schema_name().to_string();
    let raw = raw_client(&url).await;

    let v1 = backfill_model(&app_id, 1);
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &v1), ApplyOptions::default())
        .await
        .unwrap();
    storage.begin_transaction().await.unwrap();
    storage
        .insert(
            "order",
            NewRecord::new(fields(vec![
                ("name", DataValue::String("A".to_string())),
                ("price", DataValue::Integer(10)),
                ("due", DataValue::Date("2026-12-17".to_string())),
                ("status", DataValue::String("open".to_string())),
                ("note", DataValue::Null),
            ])),
        )
        .await
        .unwrap();
    storage
        .insert(
            "order",
            NewRecord::new(fields(vec![
                ("name", DataValue::String("B".to_string())),
                ("price", DataValue::Integer(20)),
                ("status", DataValue::String("done".to_string())),
                ("note", DataValue::String("note2".to_string())),
            ])),
        )
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();

    let v2 = backfill_target_v2(&v1);
    let fill = BTreeMap::from([(
        "order.code".to_string(),
        DataValue::String("C1".to_string()),
    )]);
    let plan = SchemaPlanner::plan_with_backfills(Some(&v1), &v2, &fill);
    let migration = storage
        .apply_schema_plan(plan, ApplyOptions::default())
        .await
        .unwrap();
    assert_eq!(migration.status, dadl_data::MigrationStatus::Applied);
    assert_eq!(
        storage
            .schema_state()
            .await
            .unwrap()
            .active_model
            .unwrap()
            .version,
        2
    );

    let column_types: Vec<(String, String, String)> = raw
        .query(
            "SELECT column_name::text, data_type::text, is_nullable::text \
             FROM information_schema.columns \
             WHERE table_schema = $1::text AND table_name = 'order' \
               AND column_name IN ('code', 'price', 'due', 'note') \
             ORDER BY column_name",
            &[&schema],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.get(0), row.get(1), row.get(2)))
        .collect();
    assert_eq!(
        column_types,
        vec![
            ("code".to_string(), "text".to_string(), "NO".to_string()),
            (
                "due".to_string(),
                "timestamp with time zone".to_string(),
                "YES".to_string()
            ),
            ("note".to_string(), "text".to_string(), "NO".to_string()),
            ("price".to_string(), "numeric".to_string(), "NO".to_string()),
        ]
    );

    let unique_constraint_count: i64 = raw
        .query_one(
            "SELECT count(*) FROM pg_constraint con \
             JOIN pg_class rel ON rel.oid = con.conrelid \
             JOIN pg_namespace ns ON ns.oid = rel.relnamespace \
             JOIN pg_attribute att ON att.attrelid = rel.oid AND att.attnum = ANY(con.conkey) \
             WHERE ns.nspname = $1::text AND rel.relname = 'order' \
               AND con.contype = 'u' AND att.attname = 'name'",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(unique_constraint_count, 1);

    let fk_target_team: i64 = raw
        .query_one(
            "SELECT count(*) FROM pg_constraint con \
             JOIN pg_class rel ON rel.oid = con.conrelid \
             JOIN pg_namespace ns ON ns.oid = rel.relnamespace \
             JOIN pg_class frel ON frel.oid = con.confrelid \
             JOIN pg_attribute att ON att.attrelid = rel.oid AND att.attnum = ANY(con.conkey) \
             WHERE ns.nspname = $1::text AND rel.relname = 'order' AND frel.relname = 'team' \
               AND con.contype = 'f' AND att.attname = 'owner'",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(fk_target_team, 1);

    let status_check_defs: Vec<String> = raw
        .query(
            "SELECT pg_get_constraintdef(con.oid)::text FROM pg_constraint con \
             JOIN pg_class rel ON rel.oid = con.conrelid \
             JOIN pg_namespace ns ON ns.oid = rel.relnamespace \
             JOIN pg_attribute att ON att.attrelid = rel.oid AND att.attnum = ANY(con.conkey) \
             WHERE ns.nspname = $1::text AND rel.relname = 'order' \
               AND con.contype = 'c' AND att.attname = 'status'",
            &[&schema],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get(0))
        .collect();
    assert!(
        status_check_defs
            .iter()
            .any(|definition| definition.contains("archived"))
    );

    let page = storage
        .query(
            "order",
            &Query::new(PageRequest::new(10, 0)).with_sort(vec![Sort::asc("name")]),
        )
        .await
        .unwrap();
    assert_eq!(page.total, 2);
    let first = &page.items[0];
    assert_eq!(
        first.fields.get("code"),
        Some(&DataValue::String("C1".to_string()))
    );
    assert_eq!(
        first.fields.get("price"),
        Some(&DataValue::Decimal("10".to_string()))
    );
    assert_eq!(
        first.fields.get("due"),
        Some(&DataValue::DateTime("2026-12-17T00:00:00Z".to_string()))
    );
    assert_eq!(
        first.fields.get("note"),
        Some(&DataValue::String("default-note".to_string()))
    );
    assert_eq!(
        page.items[1].fields.get("note"),
        Some(&DataValue::String("note2".to_string()))
    );

    // Missing required fill rolls back and keeps active v2.
    let mut v3 = v2.clone();
    v3.version = 3;
    let mut missing = field("field:order.missing", FieldType::String);
    missing.required = true;
    v3.entities
        .get_mut("order")
        .unwrap()
        .fields
        .insert("missing".to_string(), missing);
    let plan_v3 = SchemaPlanner::plan(Some(&v2), &v3);
    let error = storage
        .apply_schema_plan(plan_v3, ApplyOptions::default())
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        DataError::ConstraintViolation {
            kind: ConstraintKind::NotNull,
            ..
        }
    ));
    let state = storage.schema_state().await.unwrap();
    assert_eq!(state.active_model.as_ref().unwrap().version, 2);
    assert_eq!(
        state.migrations.last().unwrap().status,
        dadl_data::MigrationStatus::Failed
    );
    let missing_column_count: i64 = raw
        .query_one(
            "SELECT count(*) FROM information_schema.columns \
             WHERE table_schema = $1::text AND table_name = 'order' AND column_name = 'missing'",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(missing_column_count, 0);

    // Invalid enum tightening rolls back and keeps active v2.
    let mut v3_enum = v2.clone();
    v3_enum.version = 3;
    v3_enum
        .entities
        .get_mut("order")
        .unwrap()
        .fields
        .get_mut("status")
        .unwrap()
        .values = Some(vec!["open".to_string()]);
    let plan_enum = SchemaPlanner::plan(Some(&v2), &v3_enum);
    let error = storage
        .apply_schema_plan(plan_enum, ApplyOptions::default())
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        DataError::ConstraintViolation {
            kind: ConstraintKind::Check,
            ..
        }
    ));
    assert_eq!(
        storage
            .schema_state()
            .await
            .unwrap()
            .active_model
            .unwrap()
            .version,
        2
    );
}

#[tokio::test]
async fn postgres_materialized_computed_fields_recompute_and_backfill() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!(
                "skipping postgres materialized computed fields test: DADL_TEST_DATABASE_URL is not set"
            );
            return;
        }
    };
    let app_id = format!("pm-{}", Uuid::new_v4().simple());
    let mut user_name = field("field:user.name", FieldType::String);
    user_name.required = true;
    let mut task_title = field("field:task.title", FieldType::String);
    task_title.required = true;
    let mut task_owner = field("field:task.owner", FieldType::Reference);
    task_owner.target = Some("user".to_string());
    let mut owner_name = field("field:task.owner_name", FieldType::String);
    owner_name.computed = Some("coalesce(owner.name, \"Nobody\")".to_string());
    let mut label = field("field:task.label", FieldType::String);
    label.computed = Some("concat(title, \" / \", owner_name)".to_string());

    let make_model = |version: u32, materialized: bool| -> ApplicationModel {
        let mut owner_name = owner_name.clone();
        owner_name.materialized = materialized;
        let mut label = label.clone();
        label.materialized = materialized;
        ApplicationModel {
            version,
            application: ApplicationMeta {
                id: app_id.clone(),
                name: "Postgres Materialized".to_string(),
            },
            entities: BTreeMap::from([
                (
                    "user".to_string(),
                    entity("user", vec![("name", user_name.clone())]),
                ),
                (
                    "task".to_string(),
                    entity(
                        "task",
                        vec![
                            ("title", task_title.clone()),
                            ("owner", task_owner.clone()),
                            ("owner_name", owner_name),
                            ("label", label),
                        ],
                    ),
                ),
            ]),
            permissions: None,
            workflows: BTreeMap::new(),
            views: None,

            plugins: Vec::new(),
            plugin_lock: None,
        }
    };

    let virtual_model = make_model(1, false);
    let mut storage = PostgresStorage::connect(&url, &app_id).await.unwrap();
    storage
        .apply_schema_plan(
            SchemaPlanner::plan(None, &virtual_model),
            ApplyOptions::default(),
        )
        .await
        .unwrap();
    storage.begin_transaction().await.unwrap();
    let alice = storage
        .insert(
            "user",
            NewRecord::new(fields(vec![(
                "name",
                DataValue::String("Alice".to_string()),
            )])),
        )
        .await
        .unwrap();
    let task = storage
        .insert(
            "task",
            NewRecord::new(fields(vec![
                ("title", DataValue::String("Ship".to_string())),
                ("owner", DataValue::Uuid(alice.id)),
            ])),
        )
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();

    let materialized_model = make_model(2, true);
    let plan = SchemaPlanner::plan(Some(&virtual_model), &materialized_model);
    assert!(plan.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (
            SchemaChangeKind::AddField { entity, field },
            ChangeClass::Backfill
        ) if entity == "task" && field == "owner_name"
    )));
    storage
        .apply_schema_plan(plan, ApplyOptions::default())
        .await
        .unwrap();
    let stored = storage.get("task", task.id).await.unwrap().unwrap();
    assert_eq!(
        stored.fields.get("owner_name"),
        Some(&DataValue::String("Alice".to_string()))
    );
    assert_eq!(
        stored.fields.get("label"),
        Some(&DataValue::String("Ship / Alice".to_string()))
    );

    let client = raw_client(&url).await;
    let schema: String = client
        .query_one(
            "SELECT schema_name FROM _dadl.applications WHERE app_id = $1",
            &[&app_id],
        )
        .await
        .unwrap()
        .get(0);
    let column_count: i64 = client
        .query_one(
            "SELECT COUNT(*) FROM information_schema.columns \
             WHERE table_schema = $1 AND table_name = 'task' AND column_name IN ('owner_name', 'label')",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(column_count, 2);
    let mapping_count: i64 = client
        .query_one(
            "SELECT COUNT(*) FROM _dadl.schema_objects \
             WHERE app_id = $1 AND logical_id IN ('field:task.owner_name', 'field:task.label') \
               AND dropped_version IS NULL",
            &[&app_id],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(mapping_count, 2);

    storage.begin_transaction().await.unwrap();
    let write_computed = storage
        .insert(
            "task",
            NewRecord::new(fields(vec![
                ("title", DataValue::String("Bad".to_string())),
                ("owner_name", DataValue::String("Injected".to_string())),
            ])),
        )
        .await
        .unwrap_err();
    assert!(matches!(write_computed, DataError::SchemaConflict { .. }));
    storage.rollback_transaction().await.unwrap();

    storage.begin_transaction().await.unwrap();
    let unrelated = storage
        .insert(
            "task",
            NewRecord::new(fields(vec![(
                "title",
                DataValue::String("Unrelated".to_string()),
            )])),
        )
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();
    assert_eq!(
        unrelated.fields.get("label"),
        Some(&DataValue::String("Unrelated / Nobody".to_string()))
    );
    client
        .execute(
            &format!(
                "UPDATE {}.task SET owner_name = 'STALE', label = 'STALE' \
                 WHERE _id = $1::text::uuid",
                schema
            ),
            &[&unrelated.id.to_string()],
        )
        .await
        .unwrap();

    storage.begin_transaction().await.unwrap();
    storage
        .update(
            "task",
            task.id,
            1,
            RecordPatch::new(fields(vec![(
                "title",
                DataValue::String("Launch".to_string()),
            )])),
        )
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();

    storage.begin_transaction().await.unwrap();
    storage
        .update(
            "user",
            alice.id,
            1,
            RecordPatch::new(fields(vec![("name", DataValue::String("Bob".to_string()))])),
        )
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();
    let stored = storage.get("task", task.id).await.unwrap().unwrap();
    assert_eq!(
        stored.fields.get("owner_name"),
        Some(&DataValue::String("Bob".to_string()))
    );
    assert_eq!(
        stored.fields.get("label"),
        Some(&DataValue::String("Launch / Bob".to_string()))
    );
    // Unrelated rows are not rewritten by targeted invalidation.
    let unrelated_row = client
        .query_one(
            &format!(
                "SELECT owner_name::text, label::text FROM {}.task WHERE _id = $1::text::uuid",
                schema
            ),
            &[&unrelated.id.to_string()],
        )
        .await
        .unwrap();
    let unrelated_owner: Option<String> = unrelated_row.get(0);
    let unrelated_label: Option<String> = unrelated_row.get(1);
    assert_eq!(unrelated_owner.as_deref(), Some("STALE"));
    assert_eq!(unrelated_label.as_deref(), Some("STALE"));

    // Materialized fields are queried through their stored physical columns.
    let filtered = storage
        .query(
            "task",
            &Query::new(PageRequest::new(10, 0))
                .with_filter(Filter::Compare {
                    field: "label".to_string(),
                    operator: ComparisonOperator::Eq,
                    value: DataValue::String("Launch / Bob".to_string()),
                })
                .with_sort(vec![Sort::asc("owner_name")]),
        )
        .await
        .unwrap();
    assert_eq!(filtered.total, 1);
    assert_eq!(filtered.items[0].id, task.id);
    let sorted = storage
        .query(
            "task",
            &Query::new(PageRequest::new(10, 0)).with_sort(vec![Sort::asc("label")]),
        )
        .await
        .unwrap();
    assert_eq!(sorted.total, 2);
    assert_eq!(sorted.items[0].id, task.id);

    // Disabling materialization is destructive and drops columns/metadata.
    let restored = make_model(3, false);
    let plan = SchemaPlanner::plan(Some(&materialized_model), &restored);
    let blocked = storage
        .apply_schema_plan(plan.clone(), ApplyOptions::default())
        .await
        .unwrap_err();
    assert!(matches!(blocked, DataError::MigrationRequired { .. }));
    storage
        .apply_schema_plan(
            plan,
            ApplyOptions {
                allow_destructive: true,
            },
        )
        .await
        .unwrap();
    let column_count: i64 = client
        .query_one(
            "SELECT COUNT(*) FROM information_schema.columns \
             WHERE table_schema = $1 AND table_name = 'task' AND column_name IN ('owner_name', 'label')",
            &[&schema],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(column_count, 0);
    let dropped_count: i64 = client
        .query_one(
            "SELECT COUNT(*) FROM _dadl.schema_objects \
             WHERE app_id = $1 AND logical_id IN ('field:task.owner_name', 'field:task.label') \
               AND dropped_version IS NOT NULL",
            &[&app_id],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(dropped_count, 2);
}

#[tokio::test]
async fn postgres_revoked_tokens_persist_across_reconnect() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres revoked tokens test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("pr-{}", Uuid::new_v4().simple());
    let mut storage = PostgresStorage::connect(&url, &app_id).await.unwrap();
    storage.begin_transaction().await.unwrap();
    storage.revoke_token("hash-1", Some("jti-1")).await.unwrap();
    storage.commit_transaction().await.unwrap();
    drop(storage);

    let mut reopened = PostgresStorage::connect(&url, &app_id).await.unwrap();
    assert!(reopened.is_token_revoked("hash-1", None).await.unwrap());
    assert!(
        reopened
            .is_token_revoked("other-hash", Some("jti-1"))
            .await
            .unwrap()
    );
    assert!(
        !reopened
            .is_token_revoked("other-hash", Some("other-jti"))
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn postgres_audit_retention_prunes_by_cutoff() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres audit retention test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("pa-{}", Uuid::new_v4().simple());
    let mut title = field("field:note.title", FieldType::String);
    title.required = true;
    let model = ApplicationModel {
        version: 1,
        application: ApplicationMeta {
            id: app_id.clone(),
            name: "Postgres Audit Retention".to_string(),
        },
        entities: BTreeMap::from([("note".to_string(), entity("note", vec![("title", title)]))]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    };
    let mut storage = PostgresStorage::connect(&url, &app_id).await.unwrap();
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
        .await
        .unwrap();
    storage.begin_transaction().await.unwrap();
    let note = storage
        .insert(
            "note",
            NewRecord::new(fields(vec![(
                "title",
                DataValue::String("One".to_string()),
            )])),
        )
        .await
        .unwrap();
    storage
        .append_workflow_audit(dadl_data::NewWorkflowAuditEntry {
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

    storage.begin_transaction().await.unwrap();
    assert_eq!(storage.prune_workflow_audit(3650).await.unwrap(), 0);
    storage.commit_transaction().await.unwrap();
    assert_eq!(
        storage
            .workflow_history("note", note.id, PageRequest::new(50, 0))
            .await
            .unwrap()
            .total,
        1
    );
    storage.begin_transaction().await.unwrap();
    assert_eq!(storage.prune_workflow_audit(0).await.unwrap(), 1);
    storage.commit_transaction().await.unwrap();
    assert_eq!(
        storage
            .workflow_history("note", note.id, PageRequest::new(50, 0))
            .await
            .unwrap()
            .total,
        0
    );
}

#[tokio::test]
async fn postgres_maintenance_lock_is_exclusive_until_transaction_ends() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres maintenance lock test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("ml-{}", Uuid::new_v4().simple());
    let other_app = format!("ml-{}", Uuid::new_v4().simple());
    let mut first = PostgresStorage::connect(&url, &app_id).await.unwrap();
    let mut second = PostgresStorage::connect(&url, &app_id).await.unwrap();
    let mut other = PostgresStorage::connect(&url, &other_app).await.unwrap();

    first.begin_transaction().await.unwrap();
    second.begin_transaction().await.unwrap();
    other.begin_transaction().await.unwrap();
    assert!(
        first
            .try_acquire_maintenance_lock("workflow-audit-prune")
            .await
            .unwrap()
    );
    assert!(
        !second
            .try_acquire_maintenance_lock("workflow-audit-prune")
            .await
            .unwrap()
    );
    assert!(
        other
            .try_acquire_maintenance_lock("workflow-audit-prune")
            .await
            .unwrap()
    );
    assert!(
        first
            .try_acquire_maintenance_lock("another-maintenance")
            .await
            .unwrap()
    );
    assert!(
        !second
            .try_acquire_maintenance_lock("another-maintenance")
            .await
            .unwrap()
    );
    assert!(
        second
            .try_acquire_maintenance_lock("third-maintenance")
            .await
            .unwrap()
    );
    first.rollback_transaction().await.unwrap();
    assert!(
        second
            .try_acquire_maintenance_lock("workflow-audit-prune")
            .await
            .unwrap()
    );
    second.rollback_transaction().await.unwrap();
    other.rollback_transaction().await.unwrap();

    let mut after = PostgresStorage::connect(&url, &app_id).await.unwrap();
    after.begin_transaction().await.unwrap();
    assert!(
        after
            .try_acquire_maintenance_lock("workflow-audit-prune")
            .await
            .unwrap()
    );
    after.rollback_transaction().await.unwrap();
}

#[tokio::test]
async fn postgres_materialized_nested_chain_targeted_refresh() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!(
                "skipping postgres nested materialized test: DADL_TEST_DATABASE_URL is not set"
            );
            return;
        }
    };
    let app_id = format!("pn-{}", Uuid::new_v4().simple());
    let mut team_name = field("field:team.name", FieldType::String);
    team_name.required = true;
    let mut user_name = field("field:user.name", FieldType::String);
    user_name.required = true;
    let mut user_team = field("field:user.team", FieldType::Reference);
    user_team.target = Some("team".to_string());
    let mut task_title = field("field:task.title", FieldType::String);
    task_title.required = true;
    let mut task_owner = field("field:task.owner", FieldType::Reference);
    task_owner.target = Some("user".to_string());
    let mut team_label = field("field:task.team_label", FieldType::String);
    team_label.computed = Some("coalesce(owner.team.name, \"No team\")".to_string());
    team_label.materialized = true;
    let model = ApplicationModel {
        version: 1,
        application: ApplicationMeta {
            id: app_id.clone(),
            name: "Postgres Nested Materialized".to_string(),
        },
        entities: BTreeMap::from([
            (
                "team".to_string(),
                entity("team", vec![("name", team_name)]),
            ),
            (
                "user".to_string(),
                entity("user", vec![("name", user_name), ("team", user_team)]),
            ),
            (
                "task".to_string(),
                entity(
                    "task",
                    vec![
                        ("title", task_title),
                        ("owner", task_owner),
                        ("team_label", team_label),
                    ],
                ),
            ),
        ]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    };
    let mut storage = PostgresStorage::connect(&url, &app_id).await.unwrap();
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
        .await
        .unwrap();
    storage.begin_transaction().await.unwrap();
    let team = storage
        .insert(
            "team",
            NewRecord::new(fields(vec![(
                "name",
                DataValue::String("Core".to_string()),
            )])),
        )
        .await
        .unwrap();
    let user = storage
        .insert(
            "user",
            NewRecord::new(fields(vec![
                ("name", DataValue::String("Alice".to_string())),
                ("team", DataValue::Uuid(team.id)),
            ])),
        )
        .await
        .unwrap();
    let task = storage
        .insert(
            "task",
            NewRecord::new(fields(vec![
                ("title", DataValue::String("Ship".to_string())),
                ("owner", DataValue::Uuid(user.id)),
            ])),
        )
        .await
        .unwrap();
    let unrelated = storage
        .insert(
            "task",
            NewRecord::new(fields(vec![(
                "title",
                DataValue::String("Other".to_string()),
            )])),
        )
        .await
        .unwrap();
    assert_eq!(
        task.fields.get("team_label"),
        Some(&DataValue::String("Core".to_string()))
    );
    storage.commit_transaction().await.unwrap();

    let client = raw_client(&url).await;
    let schema: String = client
        .query_one(
            "SELECT schema_name FROM _dadl.applications WHERE app_id = $1",
            &[&app_id],
        )
        .await
        .unwrap()
        .get(0);
    client
        .execute(
            &format!(
                "UPDATE {}.task SET team_label = 'STALE' WHERE _id = $1::text::uuid",
                schema
            ),
            &[&unrelated.id.to_string()],
        )
        .await
        .unwrap();

    storage.begin_transaction().await.unwrap();
    storage
        .update(
            "team",
            team.id,
            1,
            RecordPatch::new(fields(vec![(
                "name",
                DataValue::String("Platform".to_string()),
            )])),
        )
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();
    let refreshed = storage.get("task", task.id).await.unwrap().unwrap();
    assert_eq!(
        refreshed.fields.get("team_label"),
        Some(&DataValue::String("Platform".to_string()))
    );
    let unrelated_row = client
        .query_one(
            &format!(
                "SELECT team_label::text FROM {}.task WHERE _id = $1::text::uuid",
                schema
            ),
            &[&unrelated.id.to_string()],
        )
        .await
        .unwrap();
    let unrelated_label: Option<String> = unrelated_row.get(0);
    assert_eq!(unrelated_label.as_deref(), Some("STALE"));
}

#[tokio::test]
async fn postgres_query_projection_selects_only_requested_columns() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres projection test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("qp-{}", Uuid::new_v4().simple());
    let mut title = field("field:note.title", FieldType::String);
    title.required = true;
    let mut secret = field("field:note.secret", FieldType::String);
    secret.required = true;
    let mut summary = field("field:note.summary", FieldType::String);
    summary.computed = Some("title".to_string());
    let model = ApplicationModel {
        version: 1,
        application: ApplicationMeta {
            id: app_id.clone(),
            name: "Postgres Projection".to_string(),
        },
        entities: BTreeMap::from([(
            "note".to_string(),
            entity(
                "note",
                vec![("title", title), ("secret", secret), ("summary", summary)],
            ),
        )]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    };
    let mut storage = PostgresStorage::connect(&url, &app_id).await.unwrap();
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
        .await
        .unwrap();
    storage.begin_transaction().await.unwrap();
    storage
        .insert(
            "note",
            NewRecord::new(fields(vec![
                ("title", DataValue::String("One".to_string())),
                ("secret", DataValue::String("Hidden".to_string())),
            ])),
        )
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();

    let page = storage
        .query(
            "note",
            &Query::new(PageRequest::new(10, 0)).with_projection(vec!["title".to_string()]),
        )
        .await
        .unwrap();
    assert_eq!(page.total, 1);
    assert!(page.items[0].fields.contains_key("title"));
    assert!(!page.items[0].fields.contains_key("secret"));
    assert!(!page.items[0].fields.contains_key("summary"));

    let full = storage
        .query("note", &Query::new(PageRequest::new(10, 0)))
        .await
        .unwrap();
    assert!(full.items[0].fields.contains_key("title"));
    assert!(full.items[0].fields.contains_key("secret"));

    let unknown = storage
        .query(
            "note",
            &Query::new(PageRequest::new(10, 0)).with_projection(vec!["missing".to_string()]),
        )
        .await
        .unwrap_err();
    assert!(matches!(unknown, DataError::InvalidQuery { .. }));

    let computed = storage
        .query(
            "note",
            &Query::new(PageRequest::new(10, 0)).with_projection(vec!["summary".to_string()]),
        )
        .await
        .unwrap_err();
    assert!(matches!(computed, DataError::InvalidQuery { .. }));
}

#[tokio::test]
async fn postgres_adopts_name_derived_ids_without_dropping_data() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres adoption test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("adopt-{}", Uuid::new_v4().simple());
    let mut title = field("field:note.title", FieldType::String);
    title.required = true;
    let body = field("field:note.body", FieldType::String);
    let v1 = ApplicationModel {
        version: 1,
        application: ApplicationMeta {
            id: app_id.clone(),
            name: "Postgres Adoption".to_string(),
        },
        entities: BTreeMap::from([(
            "note".to_string(),
            entity(
                "note",
                vec![("title", title.clone()), ("body", body.clone())],
            ),
        )]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    };
    let mut storage = PostgresStorage::connect(&url, &app_id).await.unwrap();
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &v1), ApplyOptions::default())
        .await
        .unwrap();
    storage.begin_transaction().await.unwrap();
    let note = storage
        .insert(
            "note",
            NewRecord::new(fields(vec![
                ("title", DataValue::String("Hello".to_string())),
                ("body", DataValue::String("World".to_string())),
            ])),
        )
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();

    let mut title_explicit = title;
    title_explicit.id = "field:title-core".to_string();
    let mut body_explicit = body;
    body_explicit.id = "field:body-core".to_string();
    let v2 = ApplicationModel {
        version: 2,
        application: v1.application.clone(),
        entities: BTreeMap::from([(
            "note".to_string(),
            EntityModel {
                id: "entity:note-core".to_string(),
                fields: BTreeMap::from([
                    ("title".to_string(), title_explicit),
                    ("body".to_string(), body_explicit),
                ]),
            },
        )]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    };
    let plan = SchemaPlanner::plan(Some(&v1), &v2);
    assert!(
        plan.changes
            .iter()
            .all(|change| change.class == ChangeClass::Additive)
    );
    storage
        .apply_schema_plan(plan, ApplyOptions::default())
        .await
        .unwrap();
    let stored = storage.get("note", note.id).await.unwrap().unwrap();
    assert_eq!(
        stored.fields.get("title"),
        Some(&DataValue::String("Hello".to_string()))
    );
    assert_eq!(
        stored.fields.get("body"),
        Some(&DataValue::String("World".to_string()))
    );

    let raw = raw_client(&url).await;
    let active_ids: Vec<String> = raw
        .query(
            "SELECT logical_id::text FROM _dadl.schema_objects \
             WHERE app_id = $1::text AND dropped_version IS NULL ORDER BY logical_id",
            &[&app_id],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get(0))
        .collect();
    assert_eq!(
        active_ids,
        vec![
            "entity:note-core".to_string(),
            "field:body-core".to_string(),
            "field:title-core".to_string(),
        ]
    );
    let old_rows: i64 = raw
        .query_one(
            "SELECT count(*)::bigint FROM _dadl.schema_objects \
             WHERE app_id = $1::text \
               AND logical_id IN ('entity:note', 'field:note.title', 'field:note.body')",
            &[&app_id],
        )
        .await
        .unwrap()
        .get(0);
    assert_eq!(old_rows, 0);
}

#[tokio::test]
async fn postgres_reference_indexes_rename_with_stable_ids() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres index rename test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("ir-{}", Uuid::new_v4().simple());
    let mut role = field("field:user_role", FieldType::Reference);
    role.target = Some("role".to_string());
    let v1 = ApplicationModel {
        version: 1,
        application: ApplicationMeta {
            id: app_id.clone(),
            name: "Postgres Index Rename".to_string(),
        },
        entities: BTreeMap::from([
            (
                "role".to_string(),
                entity(
                    "role-core",
                    vec![("name", field("field:role_name", FieldType::String))],
                ),
            ),
            (
                "user".to_string(),
                entity("user-core", vec![("role", role.clone())]),
            ),
        ]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    };
    let mut storage = PostgresStorage::connect(&url, &app_id).await.unwrap();
    let schema = storage.schema_name().to_string();
    storage
        .apply_schema_plan(SchemaPlanner::plan(None, &v1), ApplyOptions::default())
        .await
        .unwrap();
    storage.begin_transaction().await.unwrap();
    let role_record = storage
        .insert(
            "role",
            NewRecord::new(fields(vec![(
                "name",
                DataValue::String("admin".to_string()),
            )])),
        )
        .await
        .unwrap();
    let user = storage
        .insert(
            "user",
            NewRecord::new(fields(vec![("role", DataValue::Uuid(role_record.id))])),
        )
        .await
        .unwrap();
    storage.commit_transaction().await.unwrap();

    let mut v2 = v1.clone();
    v2.version = 2;
    let user_entity = v2.entities.remove("user").unwrap();
    v2.entities.insert("account".to_string(), user_entity);
    let account = v2.entities.get_mut("account").unwrap();
    let role_field = account.fields.remove("role").unwrap();
    account.fields.insert("role_ref".to_string(), role_field);
    let plan = SchemaPlanner::plan(Some(&v1), &v2);
    assert!(
        plan.changes
            .iter()
            .all(|change| change.class == ChangeClass::Additive)
    );
    storage
        .apply_schema_plan(plan, ApplyOptions::default())
        .await
        .unwrap();
    let stored = storage.get("account", user.id).await.unwrap().unwrap();
    assert_eq!(
        stored.fields.get("role_ref"),
        Some(&DataValue::Uuid(role_record.id))
    );

    let raw = raw_client(&url).await;
    let indexes: Vec<String> = raw
        .query(
            "SELECT indexname::text FROM pg_indexes \
             WHERE schemaname = $1::text AND tablename = 'account' ORDER BY indexname",
            &[&schema],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get(0))
        .collect();
    assert!(
        indexes.iter().any(|name| name == "idx_account_role_ref"),
        "{indexes:?}"
    );
    assert!(
        !indexes.iter().any(|name| name == "idx_user_role"),
        "{indexes:?}"
    );
}
