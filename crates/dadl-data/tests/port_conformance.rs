use dadl_data::{
    ApplyOptions, BackfillTransformation, ChangeClass, ComparisonOperator, ConstraintKind,
    DataError, DataValue, Filter, FilterOperator, InMemoryStorage, MigrationStatus, NewRecord,
    PageRequest, Query, RecordPatch, SchemaChange, SchemaChangeKind, SchemaPlan, Sort, StoragePort,
};
use dadl_model::{
    ApplicationMeta, ApplicationModel, DefaultValue, EntityModel, FieldModel, FieldType,
};
use serde_json::json;
use std::collections::BTreeMap;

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

fn base_model() -> ApplicationModel {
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
            id: "demo".to_string(),
            name: "Demo".to_string(),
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

async fn initialize(version: u32) -> InMemoryStorage {
    let mut storage = InMemoryStorage::new();
    let mut model = base_model();
    model.version = version;
    storage
        .apply_schema_plan(SchemaPlan::initial(model), ApplyOptions::default())
        .await
        .expect("initial schema applies");
    storage
}

#[test]
fn memory_adapter_implements_logical_port() {
    pollster::block_on(async {
        async fn smoke<P: StoragePort>(port: &mut P) -> Result<usize, DataError> {
            let plan = SchemaPlan::initial(base_model());
            port.apply_schema_plan(plan, ApplyOptions::default())
                .await?;
            port.begin_transaction().await?;
            port.insert(
                "role",
                NewRecord::new(fields(vec![(
                    "name",
                    DataValue::String("Admin".to_string()),
                )])),
            )
            .await?;
            port.commit_transaction().await?;
            let page = port
                .query("role", &Query::new(PageRequest::new(10, 0)))
                .await?;
            Ok(page.total)
        }

        let mut storage = InMemoryStorage::new();
        assert_eq!(smoke(&mut storage).await.unwrap(), 1);
    });
}

#[test]
fn capabilities_describe_logical_support() {
    pollster::block_on(async {
        let storage = InMemoryStorage::new();
        let capabilities = storage.capabilities();
        assert!(capabilities.transactions);
        assert!(capabilities.transactional_ddl);
        assert!(capabilities.json_extension);
        assert!(capabilities.sort);
        assert!(capabilities.pagination);
        assert!(capabilities.optimistic_concurrency);
        assert!(capabilities.filter_operators.contains(&FilterOperator::Eq));
        assert!(
            capabilities
                .filter_operators
                .contains(&FilterOperator::IsNull)
        );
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
    });
}

#[test]
fn failed_operation_rolls_back_transaction() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
        storage.begin_transaction().await.unwrap();
        storage
            .insert(
                "role",
                NewRecord::new(fields(vec![(
                    "name",
                    DataValue::String("Admin".to_string()),
                )])),
            )
            .await
            .unwrap();
        let error = storage
            .insert(
                "user",
                NewRecord::new(fields(vec![(
                    "email",
                    DataValue::String("missing-name@example.com".to_string()),
                )])),
            )
            .await
            .unwrap_err();
        assert!(matches!(
            error,
            DataError::ConstraintViolation {
                kind: ConstraintKind::NotNull,
                ..
            }
        ));
        storage.rollback_transaction().await.unwrap();
        let page = storage
            .query("role", &Query::new(PageRequest::new(10, 0)))
            .await
            .unwrap();
        assert_eq!(page.total, 0);
    });
}

#[test]
fn mutations_require_an_active_transaction() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
        let error = storage
            .insert(
                "role",
                NewRecord::new(fields(vec![(
                    "name",
                    DataValue::String("Admin".to_string()),
                )])),
            )
            .await
            .unwrap_err();
        assert!(matches!(error, DataError::AdapterFailure { .. }));
    });
}

#[test]
fn stale_version_conflicts_without_overwriting() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
        storage.begin_transaction().await.unwrap();
        let role = storage
            .insert(
                "role",
                NewRecord::new(fields(vec![(
                    "name",
                    DataValue::String("Admin".to_string()),
                )])),
            )
            .await
            .unwrap();
        storage.commit_transaction().await.unwrap();

        storage.begin_transaction().await.unwrap();
        let updated = storage
            .update(
                "role",
                role.id,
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
        let error = storage
            .update(
                "role",
                role.id,
                1,
                RecordPatch::new(fields(vec![(
                    "name",
                    DataValue::String("Stale".to_string()),
                )])),
            )
            .await
            .unwrap_err();
        assert!(matches!(error, DataError::ConcurrencyConflict { .. }));
        let delete_error = storage.delete("role", role.id, 1).await.unwrap_err();
        assert!(matches!(
            delete_error,
            DataError::ConcurrencyConflict { .. }
        ));
        storage.rollback_transaction().await.unwrap();

        let stored = storage.get("role", role.id).await.unwrap().unwrap();
        assert_eq!(stored.version, 2);
        assert_eq!(
            stored.fields.get("name"),
            Some(&DataValue::String("Owner".to_string()))
        );
    });
}

#[test]
fn update_increments_version_and_extra_roundtrips() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
        storage.begin_transaction().await.unwrap();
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
        assert_eq!(issue.version, 1);
        assert_eq!(issue.extra, json!({"source": "import"}));
        storage.commit_transaction().await.unwrap();

        storage.begin_transaction().await.unwrap();
        let updated = storage
            .update(
                "issue",
                issue.id,
                1,
                RecordPatch::new(fields(vec![(
                    "title",
                    DataValue::String("Second".to_string()),
                )]))
                .with_extra(json!({"source": "edit"})),
            )
            .await
            .unwrap();
        assert_eq!(updated.version, 2);
        assert_eq!(updated.extra, json!({"source": "edit"}));
        storage.commit_transaction().await.unwrap();

        let stored = storage.get("issue", issue.id).await.unwrap().unwrap();
        assert_eq!(stored.version, 2);
        assert_eq!(stored.extra, json!({"source": "edit"}));
        assert_eq!(stored.fields.get("priority"), Some(&DataValue::Integer(1)));
    });
}

#[test]
fn defaults_and_required_type_enum_checks() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
        storage.begin_transaction().await.unwrap();
        let user = storage
            .insert(
                "user",
                NewRecord::new(fields(vec![
                    ("name", DataValue::String("Alice".to_string())),
                    ("email", DataValue::String("alice@example.com".to_string())),
                ])),
            )
            .await
            .unwrap();
        assert_eq!(
            user.fields.get("status"),
            Some(&DataValue::String("active".to_string()))
        );
        assert_eq!(user.fields.get("role"), Some(&DataValue::Null));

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
                    ("title", DataValue::String("Bug".to_string())),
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
    });
}

#[test]
fn unique_foreign_key_and_delete_restrict() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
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
        storage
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

        let missing_ref = storage
            .insert(
                "user",
                NewRecord::new(fields(vec![
                    ("name", DataValue::String("Bob".to_string())),
                    ("email", DataValue::String("bob@example.com".to_string())),
                    ("role", DataValue::Uuid(uuid::Uuid::new_v4())),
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

        let delete_blocked = storage.delete("role", admin.id, 1).await.unwrap_err();
        assert!(matches!(
            delete_blocked,
            DataError::ConstraintViolation {
                kind: ConstraintKind::ForeignKey,
                ..
            }
        ));
        assert!(storage.get("role", admin.id).await.unwrap().is_some());
        storage.rollback_transaction().await.unwrap();
    });
}

#[test]
fn unknown_entity_and_field_errors() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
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
                    ("name", DataValue::String("Admin".to_string())),
                    ("ghost", DataValue::String("x".to_string())),
                ])),
            )
            .await
            .unwrap_err();
        assert!(matches!(unknown_field, DataError::SchemaConflict { .. }));
        storage.rollback_transaction().await.unwrap();
    });
}

#[test]
fn valid_query_returns_deterministic_page() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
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
        let first_page = storage.query("issue", &query).await.unwrap();
        assert_eq!(first_page.total, 3);
        assert_eq!(first_page.limit, 2);
        assert_eq!(first_page.offset, 0);
        let titles: Vec<&str> = first_page
            .items
            .iter()
            .map(|record| match record.fields.get("title") {
                Some(DataValue::String(value)) => value.as_str(),
                _ => panic!("title missing"),
            })
            .collect();
        assert_eq!(titles, vec!["a", "c"]);

        let second_query = Query::new(PageRequest::new(2, 2))
            .with_filter(Filter::Compare {
                field: "priority".to_string(),
                operator: ComparisonOperator::Gte,
                value: DataValue::Integer(1),
            })
            .with_sort(vec![Sort::asc("priority"), Sort::asc("title")]);
        let second_page = storage.query("issue", &second_query).await.unwrap();
        assert_eq!(second_page.total, 3);
        assert_eq!(second_page.items.len(), 1);
        assert_eq!(
            second_page.items[0].fields.get("title"),
            Some(&DataValue::String("b".to_string()))
        );
    });
}

#[test]
fn invalid_query_is_rejected() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
        let queries = [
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
        ];
        for query in queries {
            let error = storage.query("issue", &query).await.unwrap_err();
            assert!(
                matches!(error, DataError::InvalidQuery { .. }),
                "expected InvalidQuery, got {error:?}"
            );
        }

        let unknown_entity = storage
            .query("ghost", &Query::new(PageRequest::new(10, 0)))
            .await
            .unwrap_err();
        assert!(matches!(unknown_entity, DataError::InvalidQuery { .. }));
    });
}

#[test]
fn initial_and_additive_schema_plan_activates_version() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
        let state = storage.schema_state().await.unwrap();
        assert_eq!(state.active_model.as_ref().unwrap().version, 1);
        assert_eq!(state.migrations.len(), 1);
        assert_eq!(state.migrations[0].status, MigrationStatus::Applied);
        assert_eq!(state.migrations[0].plan_hash.len(), 64);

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
        storage.commit_transaction().await.unwrap();

        let mut target = base_model();
        target.version = 2;
        let mut severity = field("field:issue.severity", FieldType::String);
        severity.default = Some(DefaultValue::String("normal".to_string()));
        target
            .entities
            .get_mut("issue")
            .unwrap()
            .fields
            .insert("severity".to_string(), severity);
        let plan = SchemaPlan::new(
            Some(1),
            2,
            vec![SchemaChange::new(
                ChangeClass::Additive,
                SchemaChangeKind::AddField {
                    entity: "issue".to_string(),
                    field: "severity".to_string(),
                },
            )],
            target,
        );
        let record = storage
            .apply_schema_plan(plan, ApplyOptions::default())
            .await
            .unwrap();
        assert_eq!(record.status, MigrationStatus::Applied);
        let state = storage.schema_state().await.unwrap();
        assert_eq!(state.active_model.as_ref().unwrap().version, 2);
        assert_eq!(state.migrations.len(), 2);
        let stored = storage.get("issue", issue.id).await.unwrap().unwrap();
        assert_eq!(
            stored.fields.get("severity"),
            Some(&DataValue::String("normal".to_string()))
        );
    });
}

#[test]
fn destructive_plan_blocked_without_opt_in() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
        storage.begin_transaction().await.unwrap();
        let issue = storage
            .insert(
                "issue",
                NewRecord::new(fields(vec![
                    ("title", DataValue::String("First".to_string())),
                    ("priority", DataValue::Integer(7)),
                ])),
            )
            .await
            .unwrap();
        storage.commit_transaction().await.unwrap();

        let mut target = base_model();
        target.version = 2;
        target
            .entities
            .get_mut("issue")
            .unwrap()
            .fields
            .remove("priority");
        let plan = SchemaPlan::new(
            Some(1),
            2,
            vec![SchemaChange::new(
                ChangeClass::Destructive,
                SchemaChangeKind::DropField {
                    entity: "issue".to_string(),
                    field: "priority".to_string(),
                },
            )],
            target,
        );

        let error = storage
            .apply_schema_plan(plan.clone(), ApplyOptions::default())
            .await
            .unwrap_err();
        assert!(matches!(error, DataError::MigrationRequired { .. }));
        let state = storage.schema_state().await.unwrap();
        assert_eq!(state.active_model.as_ref().unwrap().version, 1);
        assert_eq!(
            state.migrations.last().unwrap().status,
            MigrationStatus::Failed
        );
        assert_eq!(
            storage
                .get("issue", issue.id)
                .await
                .unwrap()
                .unwrap()
                .fields
                .get("priority"),
            Some(&DataValue::Integer(7))
        );

        let record = storage
            .apply_schema_plan(
                plan,
                ApplyOptions {
                    allow_destructive: true,
                },
            )
            .await
            .unwrap();
        assert_eq!(record.status, MigrationStatus::Applied);
        let state = storage.schema_state().await.unwrap();
        assert_eq!(state.active_model.as_ref().unwrap().version, 2);
        let stored = storage.get("issue", issue.id).await.unwrap().unwrap();
        assert!(!stored.fields.contains_key("priority"));
    });
}

#[test]
fn backfill_plan_executes_and_requires_fill_value() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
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
        storage.commit_transaction().await.unwrap();

        let mut target = base_model();
        target.version = 2;
        let mut notes = field("field:issue.notes", FieldType::Text);
        notes.required = true;
        target
            .entities
            .get_mut("issue")
            .unwrap()
            .fields
            .insert("notes".to_string(), notes);

        let missing_fill = SchemaPlan::new(
            Some(1),
            2,
            vec![
                SchemaChange::new(
                    ChangeClass::Backfill,
                    SchemaChangeKind::AddField {
                        entity: "issue".to_string(),
                        field: "notes".to_string(),
                    },
                )
                .with_transformation(BackfillTransformation::FillNulls),
            ],
            target.clone(),
        );
        let error = storage
            .apply_schema_plan(missing_fill, ApplyOptions::default())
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
        assert_eq!(state.active_model.as_ref().unwrap().version, 1);
        assert_eq!(
            state.migrations.last().unwrap().status,
            MigrationStatus::Failed
        );

        let explicit_fill = SchemaPlan::new(
            Some(1),
            2,
            vec![
                SchemaChange::new(
                    ChangeClass::Backfill,
                    SchemaChangeKind::AddField {
                        entity: "issue".to_string(),
                        field: "notes".to_string(),
                    },
                )
                .with_transformation(BackfillTransformation::FillWith(
                    DataValue::String("filled".to_string()),
                )),
            ],
            target,
        );
        let record = storage
            .apply_schema_plan(explicit_fill, ApplyOptions::default())
            .await
            .unwrap();
        assert_eq!(record.status, MigrationStatus::Applied);
        let state = storage.schema_state().await.unwrap();
        assert_eq!(state.active_model.as_ref().unwrap().version, 2);
        let stored = storage.get("issue", issue.id).await.unwrap().unwrap();
        assert_eq!(
            stored.fields.get("notes"),
            Some(&DataValue::String("filled".to_string()))
        );
    });
}

#[test]
fn nested_transaction_is_rejected() {
    pollster::block_on(async {
        let mut storage = initialize(1).await;
        storage.begin_transaction().await.unwrap();
        let error = storage.begin_transaction().await.unwrap_err();
        assert!(matches!(error, DataError::UnsupportedCapability { .. }));
        storage
            .insert(
                "role",
                NewRecord::new(fields(vec![(
                    "name",
                    DataValue::String("Admin".to_string()),
                )])),
            )
            .await
            .unwrap();
        storage.commit_transaction().await.unwrap();
        let page = storage
            .query("role", &Query::new(PageRequest::new(10, 0)))
            .await
            .unwrap();
        assert_eq!(page.total, 1);
    });
}

#[test]
fn schema_apply_fails_while_transaction_is_open() {
    pollster::block_on(async {
        let mut storage = InMemoryStorage::new();
        storage.begin_transaction().await.unwrap();
        let error = storage
            .apply_schema_plan(SchemaPlan::initial(base_model()), ApplyOptions::default())
            .await
            .unwrap_err();
        assert!(matches!(error, DataError::SchemaConflict { .. }));
        storage.rollback_transaction().await.unwrap();
    });
}

#[test]
fn logical_dtos_model_all_mvp_values_and_schema_metadata() {
    let values = [
        DataValue::Null,
        DataValue::Boolean(true),
        DataValue::Integer(42),
        DataValue::Decimal("12.5".to_string()),
        DataValue::String("text".to_string()),
        DataValue::Date("2026-12-17".to_string()),
        DataValue::DateTime("2026-12-17T12:30:00Z".to_string()),
        DataValue::Uuid(uuid::Uuid::new_v4()),
    ];
    assert_eq!(values.len(), 8);
    assert!(values.iter().any(DataValue::is_null_for_test));

    let query = Query::new(PageRequest::new(10, 0))
        .with_filter(Filter::IsNull {
            field: "assignee".to_string(),
            is_null: true,
        })
        .with_sort(vec![Sort::desc("title")]);
    assert!(query.filter.is_some());
    assert_eq!(query.sort.len(), 1);

    let mut target = base_model();
    target.version = 2;
    let plan = SchemaPlan::new(
        Some(1),
        2,
        vec![
            SchemaChange::new(
                ChangeClass::Backfill,
                SchemaChangeKind::AddField {
                    entity: "issue".to_string(),
                    field: "notes".to_string(),
                },
            ),
            SchemaChange::new(
                ChangeClass::Destructive,
                SchemaChangeKind::DropEntity {
                    entity: "role".to_string(),
                },
            ),
        ],
        target,
    );
    assert_eq!(plan.plan_hash.len(), 64);
    assert_eq!(plan.changes[0].class, ChangeClass::Backfill);
    assert_eq!(plan.changes[1].class, ChangeClass::Destructive);
    assert!(matches!(MigrationStatus::Applied, MigrationStatus::Applied));
    assert!(matches!(MigrationStatus::Failed, MigrationStatus::Failed));
    assert!(!ApplyOptions::default().allow_destructive);
}

trait DataValueTestExt {
    fn is_null_for_test(&self) -> bool;
}

impl DataValueTestExt for DataValue {
    fn is_null_for_test(&self) -> bool {
        matches!(self, DataValue::Null)
    }
}

#[test]
fn memory_query_projection_returns_only_stored_fields() {
    pollster::block_on(async {
        let mut title = field("field:note.title", FieldType::String);
        title.required = true;
        let mut summary = field("field:note.summary", FieldType::String);
        summary.computed = Some("title".to_string());
        let model = ApplicationModel {
            version: 1,
            application: ApplicationMeta {
                id: "projection".to_string(),
                name: "Projection".to_string(),
            },
            entities: BTreeMap::from([(
                "note".to_string(),
                entity("note", vec![("title", title), ("summary", summary)]),
            )]),
            permissions: None,
            workflows: BTreeMap::new(),
            views: None,

            plugins: Vec::new(),
            plugin_lock: None,
        };
        let mut storage = InMemoryStorage::new();
        storage
            .apply_schema_plan(SchemaPlan::initial(model), ApplyOptions::default())
            .await
            .unwrap();
        storage.begin_transaction().await.unwrap();
        storage
            .insert(
                "note",
                NewRecord::new(fields(vec![(
                    "title",
                    DataValue::String("One".to_string()),
                )])),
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
        assert!(!page.items[0].fields.contains_key("summary"));
        assert_eq!(page.items[0].version, 1);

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
    });
}
