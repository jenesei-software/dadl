use dadl_data::{
    ApplyOptions, ChangeClass, ComparisonOperator, DataError, DataValue, Filter, InMemoryStorage,
    MigrationStatus, NewRecord, PageRequest, Query, RecordPatch, SchemaChangeKind, SchemaPlanner,
    Sort, StorageCapabilities, StoragePort,
};
use dadl_model::{ApplicationMeta, ApplicationModel, EntityModel, FieldModel, FieldType};
use std::collections::BTreeMap;

fn field(id: &str, field_type: FieldType) -> FieldModel {
    FieldModel::new(id, field_type)
}

fn task_model(version: u32, materialized: bool) -> ApplicationModel {
    let mut user_name = field("field:user.name", FieldType::String);
    user_name.required = true;
    let mut task_title = field("field:task.title", FieldType::String);
    task_title.required = true;
    let mut task_owner = field("field:task.owner", FieldType::Reference);
    task_owner.target = Some("user".to_string());
    let mut owner_name = field("field:task.owner_name", FieldType::String);
    owner_name.computed = Some("coalesce(owner.name, \"Nobody\")".to_string());
    owner_name.materialized = materialized;
    let mut label = field("field:task.label", FieldType::String);
    label.computed = Some("concat(title, \" / \", owner_name)".to_string());
    label.materialized = materialized;
    let user = EntityModel {
        id: "entity:user".to_string(),
        fields: BTreeMap::from([("name".to_string(), user_name)]),
    };
    let task = EntityModel {
        id: "entity:task".to_string(),
        fields: BTreeMap::from([
            ("title".to_string(), task_title),
            ("owner".to_string(), task_owner),
            ("owner_name".to_string(), owner_name),
            ("label".to_string(), label),
        ]),
    };
    ApplicationModel {
        version,
        application: ApplicationMeta {
            id: "materialized-demo".to_string(),
            name: "Materialized Demo".to_string(),
        },
        entities: BTreeMap::from([("user".to_string(), user), ("task".to_string(), task)]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    }
}

#[test]
fn materialized_fields_store_recompute_and_invalidate() {
    pollster::block_on(async {
        let virtual_model = task_model(1, false);
        let mut storage = InMemoryStorage::new();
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
                NewRecord::new(BTreeMap::from([(
                    "name".to_string(),
                    DataValue::String("Alice".to_string()),
                )])),
            )
            .await
            .unwrap();
        let task = storage
            .insert(
                "task",
                NewRecord::new(BTreeMap::from([
                    ("title".to_string(), DataValue::String("Ship".to_string())),
                    ("owner".to_string(), DataValue::Uuid(alice.id)),
                ])),
            )
            .await
            .unwrap();
        assert!(!task.fields.contains_key("owner_name"));
        storage.commit_transaction().await.unwrap();

        // Enabling materialization is a backfill that computes existing rows.
        let materialized_model = task_model(2, true);
        let plan = SchemaPlanner::plan(Some(&virtual_model), &materialized_model);
        assert!(plan.changes.iter().any(|change| matches!(
            (&change.kind, change.class),
            (
                SchemaChangeKind::AddField { entity, field },
                ChangeClass::Backfill
            ) if entity == "task" && (field == "owner_name" || field == "label")
        )));
        let migration = storage
            .apply_schema_plan(plan, ApplyOptions::default())
            .await
            .unwrap();
        assert_eq!(migration.status, MigrationStatus::Applied);
        let stored = storage.get("task", task.id).await.unwrap().unwrap();
        assert_eq!(
            stored.fields.get("owner_name"),
            Some(&DataValue::String("Alice".to_string()))
        );
        assert_eq!(
            stored.fields.get("label"),
            Some(&DataValue::String("Ship / Alice".to_string()))
        );

        // Write-time computation rejects client writes to materialized computed fields.
        storage.begin_transaction().await.unwrap();
        let write_computed = storage
            .insert(
                "task",
                NewRecord::new(BTreeMap::from([
                    ("title".to_string(), DataValue::String("Bad".to_string())),
                    (
                        "owner_name".to_string(),
                        DataValue::String("Injected".to_string()),
                    ),
                ])),
            )
            .await
            .unwrap_err();
        assert!(matches!(write_computed, DataError::SchemaConflict { .. }));
        storage.rollback_transaction().await.unwrap();

        // Same-record update recomputes materialized fields.
        storage.begin_transaction().await.unwrap();
        let updated = storage
            .update(
                "task",
                task.id,
                1,
                RecordPatch::new(BTreeMap::from([(
                    "title".to_string(),
                    DataValue::String("Launch".to_string()),
                )])),
            )
            .await
            .unwrap();
        assert_eq!(updated.version, 2);
        assert_eq!(
            updated.fields.get("label"),
            Some(&DataValue::String("Launch / Alice".to_string()))
        );
        storage.commit_transaction().await.unwrap();

        // Cross-record reference invalidation updates dependent records.
        storage.begin_transaction().await.unwrap();
        storage
            .update(
                "user",
                alice.id,
                1,
                RecordPatch::new(BTreeMap::from([(
                    "name".to_string(),
                    DataValue::String("Bob".to_string()),
                )])),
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

        // Materialized fields participate in filter/sort queries.
        let filtered = storage
            .query(
                "task",
                &Query::new(PageRequest::new(10, 0))
                    .with_filter(Filter::Compare {
                        field: "owner_name".to_string(),
                        operator: ComparisonOperator::Eq,
                        value: DataValue::String("Bob".to_string()),
                    })
                    .with_sort(vec![Sort::asc("label")]),
            )
            .await
            .unwrap();
        assert_eq!(filtered.total, 1);
    });
}

#[test]
fn nested_reference_chain_invalidates_downstream_materialized_fields() {
    pollster::block_on(async {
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
                id: "nested-materialized".to_string(),
                name: "Nested Materialized".to_string(),
            },
            entities: BTreeMap::from([
                (
                    "team".to_string(),
                    EntityModel {
                        id: "entity:team".to_string(),
                        fields: BTreeMap::from([("name".to_string(), team_name)]),
                    },
                ),
                (
                    "user".to_string(),
                    EntityModel {
                        id: "entity:user".to_string(),
                        fields: BTreeMap::from([
                            ("name".to_string(), user_name),
                            ("team".to_string(), user_team),
                        ]),
                    },
                ),
                (
                    "task".to_string(),
                    EntityModel {
                        id: "entity:task".to_string(),
                        fields: BTreeMap::from([
                            ("title".to_string(), task_title),
                            ("owner".to_string(), task_owner),
                            ("team_label".to_string(), team_label),
                        ]),
                    },
                ),
            ]),
            permissions: None,
            workflows: BTreeMap::new(),
            views: None,

            plugins: Vec::new(),
            plugin_lock: None,
        };
        let mut storage = InMemoryStorage::new();
        storage
            .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
            .await
            .unwrap();
        storage.begin_transaction().await.unwrap();
        let team = storage
            .insert(
                "team",
                NewRecord::new(BTreeMap::from([(
                    "name".to_string(),
                    DataValue::String("Core".to_string()),
                )])),
            )
            .await
            .unwrap();
        let user = storage
            .insert(
                "user",
                NewRecord::new(BTreeMap::from([
                    ("name".to_string(), DataValue::String("Alice".to_string())),
                    ("team".to_string(), DataValue::Uuid(team.id)),
                ])),
            )
            .await
            .unwrap();
        let task = storage
            .insert(
                "task",
                NewRecord::new(BTreeMap::from([
                    ("title".to_string(), DataValue::String("Ship".to_string())),
                    ("owner".to_string(), DataValue::Uuid(user.id)),
                ])),
            )
            .await
            .unwrap();
        assert_eq!(
            task.fields.get("team_label"),
            Some(&DataValue::String("Core".to_string()))
        );
        storage.commit_transaction().await.unwrap();

        storage.begin_transaction().await.unwrap();
        storage
            .update(
                "team",
                team.id,
                1,
                RecordPatch::new(BTreeMap::from([(
                    "name".to_string(),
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
    });
}

#[test]
fn unsupported_adapter_capability_is_rejected() {
    let model = task_model(1, true);
    let mut capabilities = InMemoryStorage::new().capabilities();
    capabilities.materialized_computed_fields = false;
    let error = capabilities
        .require_materialized_computed_fields(&model)
        .unwrap_err();
    assert!(matches!(
        error,
        DataError::UnsupportedCapability { capability } if capability.contains("materialized")
    ));
    let virtual_model = task_model(1, false);
    assert!(
        capabilities
            .require_materialized_computed_fields(&virtual_model)
            .is_ok()
    );
    let capabilities: StorageCapabilities = InMemoryStorage::new().capabilities();
    assert!(
        capabilities
            .require_materialized_computed_fields(&model)
            .is_ok()
    );
}

#[test]
fn materialized_recomputation_failure_rolls_back() {
    pollster::block_on(async {
        let mut price = field("field:order.price", FieldType::Decimal);
        price.required = true;
        let mut quantity = field("field:order.quantity", FieldType::Integer);
        quantity.required = true;
        let mut ratio = field("field:order.ratio", FieldType::Decimal);
        ratio.computed = Some("price / quantity".to_string());
        ratio.materialized = true;
        let model = ApplicationModel {
            version: 1,
            application: ApplicationMeta {
                id: "rollback".to_string(),
                name: "Rollback".to_string(),
            },
            entities: BTreeMap::from([(
                "order".to_string(),
                EntityModel {
                    id: "entity:order".to_string(),
                    fields: BTreeMap::from([
                        ("price".to_string(), price),
                        ("quantity".to_string(), quantity),
                        ("ratio".to_string(), ratio),
                    ]),
                },
            )]),
            permissions: None,
            workflows: BTreeMap::new(),
            views: None,

            plugins: Vec::new(),
            plugin_lock: None,
        };
        let mut storage = InMemoryStorage::new();
        storage
            .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
            .await
            .unwrap();
        storage.begin_transaction().await.unwrap();
        let stored = storage
            .insert(
                "order",
                NewRecord::new(BTreeMap::from([
                    ("price".to_string(), DataValue::Decimal("10".to_string())),
                    ("quantity".to_string(), DataValue::Integer(2)),
                ])),
            )
            .await
            .unwrap();
        assert_eq!(
            stored.fields.get("ratio"),
            Some(&DataValue::Decimal("5".to_string()))
        );
        storage.commit_transaction().await.unwrap();

        storage.begin_transaction().await.unwrap();
        let failure = storage
            .update(
                "order",
                stored.id,
                1,
                RecordPatch::new(BTreeMap::from([(
                    "quantity".to_string(),
                    DataValue::Integer(0),
                )])),
            )
            .await
            .unwrap_err();
        assert!(matches!(failure, DataError::AdapterFailure { .. }));
        storage.rollback_transaction().await.unwrap();
        let unchanged = storage.get("order", stored.id).await.unwrap().unwrap();
        assert_eq!(unchanged.version, 1);
        assert_eq!(
            unchanged.fields.get("ratio"),
            Some(&DataValue::Decimal("5".to_string()))
        );
    });
}

#[test]
fn disabling_materialization_is_destructive() {
    pollster::block_on(async {
        let materialized_model = task_model(1, true);
        let mut storage = InMemoryStorage::new();
        storage
            .apply_schema_plan(
                SchemaPlanner::plan(None, &materialized_model),
                ApplyOptions::default(),
            )
            .await
            .unwrap();
        storage.begin_transaction().await.unwrap();
        let task = storage
            .insert(
                "task",
                NewRecord::new(BTreeMap::from([(
                    "title".to_string(),
                    DataValue::String("Ship".to_string()),
                )])),
            )
            .await
            .unwrap();
        assert_eq!(
            task.fields.get("owner_name"),
            Some(&DataValue::String("Nobody".to_string()))
        );
        storage.commit_transaction().await.unwrap();

        let virtual_model = task_model(2, false);
        let plan = SchemaPlanner::plan(Some(&materialized_model), &virtual_model);
        assert!(
            plan.changes
                .iter()
                .all(|change| matches!(change.kind, SchemaChangeKind::DropField { .. }))
        );
        assert!(
            plan.changes
                .iter()
                .all(|change| change.class == ChangeClass::Destructive)
        );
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
        let stored = storage.get("task", task.id).await.unwrap().unwrap();
        assert!(!stored.fields.contains_key("owner_name"));
        assert!(!stored.fields.contains_key("label"));
        // The virtual computed field remains queryable through expression evaluation.
        let filtered = storage
            .query(
                "task",
                &Query::new(PageRequest::new(10, 0)).with_filter(Filter::Compare {
                    field: "owner_name".to_string(),
                    operator: ComparisonOperator::Eq,
                    value: DataValue::String("Nobody".to_string()),
                }),
            )
            .await
            .unwrap();
        assert_eq!(filtered.total, 1);
    });
}
