use dadl_data::{
    ApplyOptions, BackfillTransformation, ChangeClass, ConstraintKind, DataError, DataValue,
    FieldChange, InMemoryStorage, MigrationStatus, NewRecord, PageRequest, Query, SchemaChangeKind,
    SchemaPlanner, StoragePort,
};
use dadl_model::{
    ApplicationMeta, ApplicationModel, DefaultValue, EntityModel, FieldModel, FieldType,
};
use std::collections::BTreeMap;

fn field(id: &str, field_type: FieldType) -> FieldModel {
    FieldModel::new(id, field_type)
}

fn model(version: u32) -> ApplicationModel {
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

    let mut entities = BTreeMap::from([
        (
            "order".to_string(),
            EntityModel {
                id: "entity:order".to_string(),
                fields: BTreeMap::from([
                    ("name".to_string(), name),
                    ("price".to_string(), price),
                    ("due".to_string(), due),
                    ("status".to_string(), status),
                    ("note".to_string(), note),
                    ("owner".to_string(), owner),
                ]),
            },
        ),
        (
            "user".to_string(),
            EntityModel {
                id: "entity:user".to_string(),
                fields: BTreeMap::from([(
                    "name".to_string(),
                    field("field:user.name", FieldType::String),
                )]),
            },
        ),
        (
            "team".to_string(),
            EntityModel {
                id: "entity:team".to_string(),
                fields: BTreeMap::from([(
                    "name".to_string(),
                    field("field:team.name", FieldType::String),
                )]),
            },
        ),
    ]);
    // Keep BTreeMap type inference explicit in case of future helper extraction.
    let _ = &mut entities;
    ApplicationModel {
        version,
        application: ApplicationMeta {
            id: "backfill-demo".to_string(),
            name: "Backfill Demo".to_string(),
        },
        entities,
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    }
}

fn target_v2() -> ApplicationModel {
    let mut target = model(2);
    let order = target.entities.get_mut("order").unwrap();
    let mut code = field("field:order.code", FieldType::String);
    code.required = true;
    order.fields.insert("code".to_string(), code);
    let price = order.fields.get_mut("price").unwrap();
    price.field_type = FieldType::Decimal;
    let due = order.fields.get_mut("due").unwrap();
    due.field_type = FieldType::Datetime;
    let note = order.fields.get_mut("note").unwrap();
    note.required = true;
    note.default = Some(DefaultValue::String("default-note".to_string()));
    let name = order.fields.get_mut("name").unwrap();
    name.unique = true;
    let status = order.fields.get_mut("status").unwrap();
    status.values = Some(vec![
        "open".to_string(),
        "done".to_string(),
        "archived".to_string(),
    ]);
    let owner = order.fields.get_mut("owner").unwrap();
    owner.target = Some("team".to_string());
    target
}

fn fields(entries: Vec<(&str, DataValue)>) -> BTreeMap<String, DataValue> {
    entries
        .into_iter()
        .map(|(name, value)| (name.to_string(), value))
        .collect()
}

async fn initialized() -> InMemoryStorage {
    let mut storage = InMemoryStorage::new();
    storage
        .apply_schema_plan(
            SchemaPlanner::plan(None, &model(1)),
            ApplyOptions::default(),
        )
        .await
        .unwrap();
    storage
}

#[test]
fn planner_attaches_backfill_transformations_and_fill_values() {
    let v1 = model(1);
    let v2 = target_v2();
    let plan_without_fill = SchemaPlanner::plan(Some(&v1), &v2);
    let mut fill = BTreeMap::new();
    fill.insert(
        "order.code".to_string(),
        DataValue::String("C1".to_string()),
    );
    let plan = SchemaPlanner::plan_with_backfills(Some(&v1), &v2, &fill);
    assert_ne!(plan_without_fill.plan_hash, plan.plan_hash);

    fn change_for<'a>(
        plan: &'a dadl_data::SchemaPlan,
        field: &str,
    ) -> Option<&'a dadl_data::SchemaChange> {
        plan.changes
            .iter()
            .find(|change| {
                matches!(
                    &change.kind,
                    SchemaChangeKind::AlterField { field: f, .. } if f == field
                )
            })
            .or_else(|| {
                plan.changes.iter().find(|change| {
                    matches!(
                        &change.kind,
                        SchemaChangeKind::AddField { field: f, .. } if f == field
                    )
                })
            })
    }
    let code = change_for(&plan, "code").unwrap();
    assert_eq!(code.class, ChangeClass::Backfill);
    assert_eq!(
        code.transformation,
        Some(BackfillTransformation::FillWith(DataValue::String(
            "C1".to_string()
        )))
    );
    let code_without_fill = change_for(&plan_without_fill, "code").unwrap();
    assert_eq!(
        code_without_fill.transformation,
        Some(BackfillTransformation::FillNulls)
    );

    for (field_name, expected_class, expected_change, expected_transformation) in [
        (
            "price",
            ChangeClass::Backfill,
            FieldChange::Type {
                from: FieldType::Integer,
                to: FieldType::Decimal,
            },
            BackfillTransformation::Convert {
                from: FieldType::Integer,
                to: FieldType::Decimal,
            },
        ),
        (
            "due",
            ChangeClass::Backfill,
            FieldChange::Type {
                from: FieldType::Date,
                to: FieldType::Datetime,
            },
            BackfillTransformation::Convert {
                from: FieldType::Date,
                to: FieldType::Datetime,
            },
        ),
        (
            "note",
            ChangeClass::Backfill,
            FieldChange::Required {
                from: false,
                to: true,
            },
            BackfillTransformation::FillNulls,
        ),
        (
            "name",
            ChangeClass::Backfill,
            FieldChange::Unique {
                from: false,
                to: true,
            },
            BackfillTransformation::Validate,
        ),
        (
            "status",
            ChangeClass::Backfill,
            FieldChange::Values {
                from: Some(vec!["open".to_string(), "done".to_string()]),
                to: Some(vec![
                    "open".to_string(),
                    "done".to_string(),
                    "archived".to_string(),
                ]),
            },
            BackfillTransformation::RebuildConstraint,
        ),
        (
            "owner",
            ChangeClass::Backfill,
            FieldChange::Target {
                from: Some("user".to_string()),
                to: Some("team".to_string()),
            },
            BackfillTransformation::RebuildConstraint,
        ),
    ] {
        let change = plan.changes.iter().find(|change| {
            matches!(
                &change.kind,
                SchemaChangeKind::AlterField { field, change: actual, .. }
                    if field == field_name && *actual == expected_change
            )
        });
        let change = change.unwrap_or_else(|| panic!("missing alteration for {field_name}"));
        assert_eq!(change.class, expected_class);
        assert_eq!(change.transformation, Some(expected_transformation));
    }
}

#[test]
fn memory_applies_all_backfill_transformations() {
    pollster::block_on(async {
        let mut storage = initialized().await;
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

        let v1 = model(1);
        let v2 = target_v2();
        let mut fill = BTreeMap::new();
        fill.insert(
            "order.code".to_string(),
            DataValue::String("C1".to_string()),
        );
        let plan = SchemaPlanner::plan_with_backfills(Some(&v1), &v2, &fill);
        let migration = storage
            .apply_schema_plan(plan, ApplyOptions::default())
            .await
            .unwrap();
        assert_eq!(migration.status, MigrationStatus::Applied);
        let state = storage.schema_state().await.unwrap();
        assert_eq!(state.active_model.as_ref().unwrap().version, 2);

        let page = storage
            .query(
                "order",
                &Query::new(PageRequest::new(10, 0)).with_sort(vec![dadl_data::Sort::asc("name")]),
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
        let second = &page.items[1];
        assert_eq!(
            second.fields.get("code"),
            Some(&DataValue::String("C1".to_string()))
        );
        assert_eq!(
            second.fields.get("price"),
            Some(&DataValue::Decimal("20".to_string()))
        );
        assert_eq!(second.fields.get("due"), Some(&DataValue::Null));
        assert_eq!(
            second.fields.get("note"),
            Some(&DataValue::String("note2".to_string()))
        );
    });
}

#[test]
fn memory_backfill_validation_failures_are_atomic() {
    pollster::block_on(async {
        // Duplicate unique validation failure.
        let mut storage = initialized().await;
        storage.begin_transaction().await.unwrap();
        for name in ["same", "same"] {
            storage
                .insert(
                    "order",
                    NewRecord::new(fields(vec![
                        ("name", DataValue::String(name.to_string())),
                        ("price", DataValue::Integer(1)),
                    ])),
                )
                .await
                .unwrap();
        }
        storage.commit_transaction().await.unwrap();
        let mut v2_unique = target_v2();
        let order = v2_unique.entities.get_mut("order").unwrap();
        order.fields.insert(
            "code".to_string(),
            field("field:order.code", FieldType::String),
        );
        let plan = SchemaPlanner::plan_with_backfills(
            Some(&model(1)),
            &v2_unique,
            &BTreeMap::from([(
                "order.code".to_string(),
                DataValue::String("C1".to_string()),
            )]),
        );
        let error = storage
            .apply_schema_plan(plan, ApplyOptions::default())
            .await
            .unwrap_err();
        assert!(matches!(
            error,
            DataError::ConstraintViolation {
                kind: ConstraintKind::Unique,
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
            1
        );

        // Invalid enum value failure.
        let mut storage = initialized().await;
        storage.begin_transaction().await.unwrap();
        storage
            .insert(
                "order",
                NewRecord::new(fields(vec![
                    ("name", DataValue::String("A".to_string())),
                    ("price", DataValue::Integer(1)),
                    ("status", DataValue::String("done".to_string())),
                ])),
            )
            .await
            .unwrap();
        storage.commit_transaction().await.unwrap();
        let mut v2_enum = model(2);
        v2_enum
            .entities
            .get_mut("order")
            .unwrap()
            .fields
            .get_mut("status")
            .unwrap()
            .values = Some(vec!["open".to_string()]);
        let plan = SchemaPlanner::plan(Some(&model(1)), &v2_enum);
        let error = storage
            .apply_schema_plan(plan, ApplyOptions::default())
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
            1
        );

        // Missing reference target failure.
        let mut storage = initialized().await;
        storage.begin_transaction().await.unwrap();
        let user = storage
            .insert(
                "user",
                NewRecord::new(fields(vec![("name", DataValue::String("U".to_string()))])),
            )
            .await
            .unwrap();
        storage
            .insert(
                "order",
                NewRecord::new(fields(vec![
                    ("name", DataValue::String("A".to_string())),
                    ("price", DataValue::Integer(1)),
                    ("owner", DataValue::Uuid(user.id)),
                ])),
            )
            .await
            .unwrap();
        storage.commit_transaction().await.unwrap();
        let mut v2_ref = model(2);
        v2_ref
            .entities
            .get_mut("order")
            .unwrap()
            .fields
            .get_mut("owner")
            .unwrap()
            .target = Some("team".to_string());
        let plan = SchemaPlanner::plan(Some(&model(1)), &v2_ref);
        let error = storage
            .apply_schema_plan(plan, ApplyOptions::default())
            .await
            .unwrap_err();
        assert!(matches!(
            error,
            DataError::ConstraintViolation {
                kind: ConstraintKind::ForeignKey,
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
            1
        );
    });
}
