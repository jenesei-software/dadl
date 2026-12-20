use dadl_data::{
    ApplyOptions, ChangeClass, DataError, DataValue, Filter, InMemoryStorage, MigrationStatus,
    NewRecord, PageRequest, Query, SchemaChangeKind, SchemaPlanner, Sort, StoragePort,
};
use dadl_model::{ApplicationMeta, ApplicationModel, EntityModel, FieldModel, FieldType};
use std::collections::BTreeMap;

fn field(id: &str, field_type: FieldType) -> FieldModel {
    FieldModel::new(id, field_type)
}

fn order_model(version: u32, subtotal_computed: bool) -> ApplicationModel {
    let mut price = field("field:order.price", FieldType::Decimal);
    price.required = true;
    let mut quantity = field("field:order.quantity", FieldType::Integer);
    quantity.required = true;
    let mut subtotal = field("field:order.subtotal", FieldType::Decimal);
    if subtotal_computed {
        subtotal.computed = Some("price * quantity".to_string());
    }
    let fields = BTreeMap::from([
        ("price".to_string(), price),
        ("quantity".to_string(), quantity),
        ("subtotal".to_string(), subtotal),
    ]);
    ApplicationModel {
        version,
        application: ApplicationMeta {
            id: "computed-demo".to_string(),
            name: "Computed Demo".to_string(),
        },
        entities: BTreeMap::from([(
            "order".to_string(),
            EntityModel {
                id: "entity:order".to_string(),
                fields,
            },
        )]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    }
}

fn record_fields() -> BTreeMap<String, DataValue> {
    BTreeMap::from([
        ("price".to_string(), DataValue::Decimal("10.0".to_string())),
        ("quantity".to_string(), DataValue::Integer(3)),
    ])
}

#[test]
fn planner_and_memory_adapter_enforce_virtual_computed_fields() {
    pollster::block_on(async {
        let model = order_model(1, true);
        let initial = SchemaPlanner::plan(None, &model);
        assert_eq!(initial.changes.len(), 1);
        assert!(matches!(
            &initial.changes[0].kind,
            SchemaChangeKind::CreateEntity { entity } if entity == "order"
        ));

        let mut storage = InMemoryStorage::new();
        storage
            .apply_schema_plan(initial, ApplyOptions::default())
            .await
            .unwrap();
        storage.begin_transaction().await.unwrap();
        let record = storage
            .insert("order", NewRecord::new(record_fields()))
            .await
            .unwrap();
        assert!(!record.fields.contains_key("subtotal"));
        assert_eq!(
            record.fields.get("price"),
            Some(&DataValue::Decimal("10.0".to_string()))
        );
        let write_computed = storage
            .insert(
                "order",
                NewRecord::new(BTreeMap::from([
                    ("price".to_string(), DataValue::Decimal("1.0".to_string())),
                    ("quantity".to_string(), DataValue::Integer(1)),
                    (
                        "subtotal".to_string(),
                        DataValue::Decimal("1.0".to_string()),
                    ),
                ])),
            )
            .await
            .unwrap_err();
        assert!(matches!(write_computed, DataError::SchemaConflict { .. }));
        storage.commit_transaction().await.unwrap();

        let filtered = storage
            .query(
                "order",
                &Query::new(PageRequest::new(10, 0)).with_filter(Filter::Compare {
                    field: "subtotal".to_string(),
                    operator: dadl_data::ComparisonOperator::Eq,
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

        // Computed-only changes produce no physical plan changes.
        let mut v2 = order_model(2, true);
        let mut doubled = field("field:order.doubled", FieldType::Decimal);
        doubled.computed = Some("subtotal * 2".to_string());
        v2.entities
            .get_mut("order")
            .unwrap()
            .fields
            .insert("doubled".to_string(), doubled);
        let plan = SchemaPlanner::plan(Some(&model), &v2);
        assert!(plan.changes.is_empty());
        let migration = storage
            .apply_schema_plan(plan, ApplyOptions::default())
            .await
            .unwrap();
        assert_eq!(migration.status, MigrationStatus::Applied);
        let state = storage.schema_state().await.unwrap();
        assert_eq!(state.active_model.as_ref().unwrap().version, 2);
        let stored = storage.get("order", record.id).await.unwrap().unwrap();
        assert!(!stored.fields.contains_key("doubled"));
    });
}

#[test]
fn stored_to_computed_transition_drops_physical_field() {
    pollster::block_on(async {
        let stored_model = order_model(1, false);
        let mut storage = InMemoryStorage::new();
        storage
            .apply_schema_plan(
                SchemaPlanner::plan(None, &stored_model),
                ApplyOptions::default(),
            )
            .await
            .unwrap();
        storage.begin_transaction().await.unwrap();
        let record = storage
            .insert(
                "order",
                NewRecord::new(BTreeMap::from([
                    ("price".to_string(), DataValue::Decimal("10.0".to_string())),
                    ("quantity".to_string(), DataValue::Integer(3)),
                    (
                        "subtotal".to_string(),
                        DataValue::Decimal("30.0".to_string()),
                    ),
                ])),
            )
            .await
            .unwrap();
        storage.commit_transaction().await.unwrap();

        let computed_model = order_model(2, true);
        let plan = SchemaPlanner::plan(Some(&stored_model), &computed_model);
        assert!(plan.changes.iter().any(|change| matches!(
            (&change.kind, change.class),
            (
                SchemaChangeKind::DropField { entity, field },
                ChangeClass::Destructive
            ) if entity == "order" && field == "subtotal"
        )));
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
        let stored = storage.get("order", record.id).await.unwrap().unwrap();
        assert!(!stored.fields.contains_key("subtotal"));
        assert!(stored.fields.contains_key("price"));
        let null_filtered = storage
            .query(
                "order",
                &Query::new(PageRequest::new(10, 0)).with_filter(Filter::IsNull {
                    field: "subtotal".to_string(),
                    is_null: true,
                }),
            )
            .await
            .unwrap();
        assert_eq!(null_filtered.total, 0);

        // Computed-to-stored transition becomes an additive physical field.
        let mut restored = order_model(3, false);
        restored
            .entities
            .get_mut("order")
            .unwrap()
            .fields
            .get_mut("subtotal")
            .unwrap()
            .default = Some(dadl_model::DefaultValue::Decimal("0".to_string()));
        let plan = SchemaPlanner::plan(Some(&computed_model), &restored);
        assert!(plan.changes.iter().any(|change| matches!(
            (&change.kind, change.class),
            (
                SchemaChangeKind::AddField { entity, field },
                ChangeClass::Additive
            ) if entity == "order" && field == "subtotal"
        )));
    });
}
