use dadl_data::{
    ApplyOptions, ChangeClass, DataError, DataValue, FieldChange, InMemoryStorage, MigrationStatus,
    NewRecord, PageRequest, Query, SchemaChangeKind, SchemaPlan, SchemaPlanner, StoragePort,
};
use dadl_model::{
    ApplicationMeta, ApplicationModel, DefaultValue, EntityModel, FieldModel, FieldType,
};
use std::collections::BTreeMap;

fn field(id: &str, field_type: FieldType) -> FieldModel {
    FieldModel::new(id, field_type)
}

fn entity(id: &str, fields: Vec<(&str, FieldModel)>) -> EntityModel {
    EntityModel {
        id: id.to_string(),
        fields: fields
            .into_iter()
            .map(|(name, model)| (name.to_string(), model))
            .collect(),
    }
}

fn stable_model(version: u32) -> ApplicationModel {
    let mut title = field("field:issue_title", FieldType::String);
    title.required = true;
    let mut priority = field("field:issue_priority", FieldType::Integer);
    priority.default = Some(DefaultValue::Integer(1));
    let mut status = field("field:issue_status", FieldType::Enum);
    status.values = Some(vec!["open".to_string(), "done".to_string()]);
    status.default = Some(DefaultValue::String("open".to_string()));
    let mut code = field("field:issue_code", FieldType::String);
    code.required = true;
    code.default = Some(DefaultValue::String("X".to_string()));
    let notes = field("field:notes", FieldType::String);
    let mut link = field("field:issue_link", FieldType::Reference);
    link.target = Some("note".to_string());

    let mut body = field("field:note_body", FieldType::Text);
    body.required = true;

    let mut entities = BTreeMap::new();
    entities.insert(
        "issue".to_string(),
        entity(
            "entity:issue-core",
            vec![
                ("title", title),
                ("priority", priority),
                ("status", status),
                ("code", code),
                ("notes", notes),
                ("link", link),
            ],
        ),
    );
    entities.insert(
        "note".to_string(),
        entity("entity:note_core", vec![("body", body)]),
    );
    ApplicationModel {
        version,
        application: ApplicationMeta {
            id: "planner-demo".to_string(),
            name: "Planner Demo".to_string(),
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

#[test]
fn initial_and_identical_plans() {
    let target = stable_model(1);
    let initial = SchemaPlanner::plan(None, &target);
    assert_eq!(initial.from_version, None);
    assert_eq!(initial.to_version, 1);
    assert_eq!(initial.changes, SchemaPlan::initial(target.clone()).changes);
    assert!(
        initial
            .changes
            .iter()
            .all(|change| change.class == ChangeClass::Additive)
    );

    let unchanged = SchemaPlanner::plan(Some(&target), &target);
    assert_eq!(unchanged.from_version, Some(1));
    assert!(unchanged.changes.is_empty());
}

#[test]
fn stable_id_rename_vs_name_only_entity_change() {
    let mut current = stable_model(1);
    current.entities.insert(
        "legacy".to_string(),
        entity(
            "entity:legacy",
            vec![("name", field("field:legacy_name", FieldType::String))],
        ),
    );
    let mut target = stable_model(2);
    let issue = target.entities.remove("issue").unwrap();
    target.entities.insert("work_item".to_string(), issue);
    target.entities.insert(
        "modern".to_string(),
        entity(
            "entity:modern",
            vec![("name", field("field:modern_name", FieldType::String))],
        ),
    );

    let plan = SchemaPlanner::plan(Some(&current), &target);
    assert!(plan.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (SchemaChangeKind::RenameEntity { from, to }, ChangeClass::Additive)
            if from == "issue" && to == "work_item"
    )));
    assert!(plan.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (SchemaChangeKind::DropEntity { entity }, ChangeClass::Destructive) if entity == "legacy"
    )));
    assert!(plan.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (SchemaChangeKind::CreateEntity { entity }, ChangeClass::Additive) if entity == "modern"
    )));
}

#[test]
fn field_add_and_drop_classification() {
    let current = stable_model(1);
    let mut target = stable_model(2);
    let issue = target.entities.get_mut("issue").unwrap();
    issue
        .fields
        .insert("extra".to_string(), field("field:extra", FieldType::String));
    let mut owner = field("field:owner", FieldType::String);
    owner.required = true;
    issue.fields.insert("owner".to_string(), owner);
    issue.fields.remove("priority");

    let plan = SchemaPlanner::plan(Some(&current), &target);
    assert!(plan.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (SchemaChangeKind::AddField { entity, field }, ChangeClass::Additive)
            if entity == "issue" && field == "extra"
    )));
    assert!(plan.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (SchemaChangeKind::AddField { entity, field }, ChangeClass::Backfill)
            if entity == "issue" && field == "owner"
    )));
    assert!(plan.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (SchemaChangeKind::DropField { entity, field }, ChangeClass::Destructive)
            if entity == "issue" && field == "priority"
    )));
}

#[test]
fn stable_id_field_rename_vs_name_only_change() {
    let current = stable_model(1);
    let mut target = stable_model(2);
    let issue = target.entities.get_mut("issue").unwrap();
    let title = issue.fields.remove("title").unwrap();
    issue.fields.insert("summary".to_string(), title);
    issue.fields.remove("status");
    let mut state = field("field:issue_state", FieldType::Enum);
    state.values = Some(vec!["open".to_string(), "done".to_string()]);
    issue.fields.insert("state".to_string(), state);

    let plan = SchemaPlanner::plan(Some(&current), &target);
    assert!(plan.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (SchemaChangeKind::RenameField { entity, from, to }, ChangeClass::Additive)
            if entity == "issue" && from == "title" && to == "summary"
    )));
    assert!(plan.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (SchemaChangeKind::DropField { entity, field }, ChangeClass::Destructive)
            if entity == "issue" && field == "status"
    )));
    assert!(plan.changes.iter().any(|change| matches!(
        (&change.kind, change.class),
        (SchemaChangeKind::AddField { entity, field }, ChangeClass::Additive)
            if entity == "issue" && field == "state"
    )));
}

#[test]
fn field_change_classification() {
    let current = stable_model(1);
    let mut target = stable_model(2);
    let issue = target.entities.get_mut("issue").unwrap();
    let priority = issue.fields.get_mut("priority").unwrap();
    priority.field_type = FieldType::Decimal;
    priority.default = None;
    let title = issue.fields.get_mut("title").unwrap();
    title.field_type = FieldType::Integer;
    let code = issue.fields.get_mut("code").unwrap();
    code.required = false;
    code.default = Some(DefaultValue::String("Y".to_string()));
    let notes = issue.fields.get_mut("notes").unwrap();
    notes.required = true;
    let link = issue.fields.get_mut("link").unwrap();
    link.target = Some("issue".to_string());
    let title_after = issue.fields.get_mut("title").unwrap();
    title_after.unique = true;
    let status = issue.fields.get_mut("status").unwrap();
    status.values = Some(vec![
        "open".to_string(),
        "done".to_string(),
        "archived".to_string(),
    ]);

    let plan = SchemaPlanner::plan(Some(&current), &target);
    let alter = |entity: &str, field: &str| -> Vec<(ChangeClass, FieldChange)> {
        plan.changes
            .iter()
            .filter_map(|schema_change| match &schema_change.kind {
                SchemaChangeKind::AlterField {
                    entity: e,
                    field: f,
                    change: field_change,
                } if e == entity && f == field => Some((schema_change.class, field_change.clone())),
                _ => None,
            })
            .collect()
    };

    assert!(alter("issue", "priority").contains(&(
        ChangeClass::Backfill,
        FieldChange::Type {
            from: FieldType::Integer,
            to: FieldType::Decimal,
        }
    )));
    assert!(alter("issue", "title").contains(&(
        ChangeClass::Destructive,
        FieldChange::Type {
            from: FieldType::String,
            to: FieldType::Integer,
        }
    )));
    assert!(alter("issue", "title").contains(&(
        ChangeClass::Backfill,
        FieldChange::Unique {
            from: false,
            to: true,
        }
    )));
    assert!(alter("issue", "code").contains(&(
        ChangeClass::Additive,
        FieldChange::Required {
            from: true,
            to: false,
        }
    )));
    assert!(alter("issue", "code").contains(&(
        ChangeClass::Additive,
        FieldChange::Default {
            from: Some(DefaultValue::String("X".to_string())),
            to: Some(DefaultValue::String("Y".to_string())),
        }
    )));
    assert!(alter("issue", "notes").contains(&(
        ChangeClass::Backfill,
        FieldChange::Required {
            from: false,
            to: true,
        }
    )));
    assert!(alter("issue", "link").contains(&(
        ChangeClass::Backfill,
        FieldChange::Target {
            from: Some("note".to_string()),
            to: Some("issue".to_string()),
        }
    )));
    assert!(alter("issue", "status").contains(&(
        ChangeClass::Backfill,
        FieldChange::Values {
            from: Some(vec!["open".to_string(), "done".to_string()]),
            to: Some(vec![
                "open".to_string(),
                "done".to_string(),
                "archived".to_string(),
            ]),
        }
    )));
}

#[test]
fn deterministic_plan_order_and_hash() {
    let current = stable_model(1);
    let mut target = stable_model(2);
    let issue = target.entities.remove("issue").unwrap();
    target.entities.insert("work_item".to_string(), issue);
    target.entities.insert(
        "brand_new".to_string(),
        entity(
            "entity:brand_new",
            vec![("name", field("field:name", FieldType::String))],
        ),
    );
    target.entities.remove("note");
    let work_item = target.entities.get_mut("work_item").unwrap();
    work_item
        .fields
        .insert("extra".to_string(), field("field:extra", FieldType::String));

    let first = SchemaPlanner::plan(Some(&current), &target);
    let second = SchemaPlanner::plan(Some(&current), &target);
    assert_eq!(first.changes, second.changes);
    assert_eq!(first.plan_hash, second.plan_hash);
    assert_eq!(first.plan_hash.len(), 64);
    let classes: Vec<ChangeClass> = first.changes.iter().map(|change| change.class).collect();
    let first_destructive = classes
        .iter()
        .position(|class| *class == ChangeClass::Destructive)
        .unwrap();
    let last_additive_before_drop = classes[..first_destructive]
        .iter()
        .rposition(|class| *class == ChangeClass::Additive);
    assert!(last_additive_before_drop.is_some());
}

#[test]
fn memory_adapter_applies_planned_rename_and_additive_alter() {
    pollster::block_on(async {
        let current = stable_model(1);
        let mut storage = InMemoryStorage::new();
        storage
            .apply_schema_plan(SchemaPlanner::plan(None, &current), ApplyOptions::default())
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

        let mut target = stable_model(2);
        let issue_entity = target.entities.remove("issue").unwrap();
        target
            .entities
            .insert("work_item".to_string(), issue_entity);
        let work_item = target.entities.get_mut("work_item").unwrap();
        let title = work_item.fields.remove("title").unwrap();
        work_item.fields.insert("summary".to_string(), title);
        let code = work_item.fields.get_mut("code").unwrap();
        code.required = false;
        code.default = Some(DefaultValue::String("Y".to_string()));
        let mut extra = field("field:extra", FieldType::String);
        extra.default = Some(DefaultValue::String("n".to_string()));
        work_item.fields.insert("extra".to_string(), extra);

        let plan = SchemaPlanner::plan(Some(&current), &target);
        assert!(
            plan.changes
                .iter()
                .all(|change| change.class == ChangeClass::Additive)
        );
        let migration = storage
            .apply_schema_plan(plan, ApplyOptions::default())
            .await
            .unwrap();
        assert_eq!(migration.status, MigrationStatus::Applied);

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
        assert!(matches!(
            storage
                .query("issue", &Query::new(PageRequest::new(10, 0)))
                .await,
            Err(DataError::InvalidQuery { .. })
        ));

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
    });
}

#[test]
fn memory_destructive_type_alter_requires_opt_in_and_backfill_rejected() {
    pollster::block_on(async {
        let current = stable_model(1);
        let mut storage = InMemoryStorage::new();
        storage
            .apply_schema_plan(SchemaPlanner::plan(None, &current), ApplyOptions::default())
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
        assert_eq!(issue.fields.get("priority"), Some(&DataValue::Integer(1)));
        storage.commit_transaction().await.unwrap();

        let mut target = stable_model(2);
        let priority = target
            .entities
            .get_mut("issue")
            .unwrap()
            .fields
            .get_mut("priority")
            .unwrap();
        priority.field_type = FieldType::String;
        priority.default = None;
        let plan = SchemaPlanner::plan(Some(&current), &target);
        assert!(plan.changes.iter().any(|change| matches!(
            (&change.kind, change.class),
            (SchemaChangeKind::AlterField { field, change: FieldChange::Type { .. }, .. }, ChangeClass::Destructive)
                if field == "priority"
        )));

        let blocked = storage
            .apply_schema_plan(plan.clone(), ApplyOptions::default())
            .await
            .unwrap_err();
        assert!(matches!(blocked, DataError::MigrationRequired { .. }));
        let state = storage.schema_state().await.unwrap();
        assert_eq!(state.active_model.as_ref().unwrap().version, 1);

        storage
            .apply_schema_plan(
                plan,
                ApplyOptions {
                    allow_destructive: true,
                },
            )
            .await
            .unwrap();
        let stored = storage.get("issue", issue.id).await.unwrap().unwrap();
        assert_eq!(stored.fields.get("priority"), Some(&DataValue::Null));

        let mut target_backfill = target.clone();
        target_backfill.version = 3;
        let issue_entity = target_backfill.entities.get_mut("issue").unwrap();
        let mut required_new = field("field:required_new", FieldType::String);
        required_new.required = true;
        issue_entity
            .fields
            .insert("required_new".to_string(), required_new);
        let backfill_plan = SchemaPlanner::plan(Some(&target), &target_backfill);
        assert!(
            backfill_plan
                .changes
                .iter()
                .any(|change| change.class == ChangeClass::Backfill)
        );
        let error = storage
            .apply_schema_plan(backfill_plan, ApplyOptions::default())
            .await
            .unwrap_err();
        assert!(matches!(
            error,
            DataError::ConstraintViolation {
                kind: dadl_data::ConstraintKind::NotNull,
                ..
            }
        ));
        let state = storage.schema_state().await.unwrap();
        assert_eq!(state.active_model.as_ref().unwrap().version, 2);

        let mut fill = BTreeMap::new();
        fill.insert(
            "issue.required_new".to_string(),
            DataValue::String("filled".to_string()),
        );
        let filled_plan =
            SchemaPlanner::plan_with_backfills(Some(&target), &target_backfill, &fill);
        storage
            .apply_schema_plan(filled_plan, ApplyOptions::default())
            .await
            .unwrap();
        let stored = storage.get("issue", issue.id).await.unwrap().unwrap();
        assert_eq!(
            stored.fields.get("required_new"),
            Some(&DataValue::String("filled".to_string()))
        );
        let state = storage.schema_state().await.unwrap();
        assert_eq!(state.active_model.as_ref().unwrap().version, 3);
    });
}

#[test]
fn name_derived_ids_are_adopted_without_drop_create() {
    pollster::block_on(async {
        let mut title = field("field:note.title", FieldType::String);
        title.required = true;
        let body = field("field:note.body", FieldType::String);
        let current = ApplicationModel {
            version: 1,
            application: ApplicationMeta {
                id: "adopt-demo".to_string(),
                name: "Adopt Demo".to_string(),
            },
            entities: BTreeMap::from([(
                "note".to_string(),
                entity(
                    "entity:note",
                    vec![("title", title.clone()), ("body", body.clone())],
                ),
            )]),
            permissions: None,
            workflows: BTreeMap::new(),
            views: None,

            plugins: Vec::new(),
            plugin_lock: None,
        };
        let mut storage = InMemoryStorage::new();
        storage
            .apply_schema_plan(SchemaPlanner::plan(None, &current), ApplyOptions::default())
            .await
            .unwrap();
        storage.begin_transaction().await.unwrap();
        let record = storage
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
        let target = ApplicationModel {
            version: 2,
            application: current.application.clone(),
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
        let plan = SchemaPlanner::plan(Some(&current), &target);
        assert!(
            plan.changes
                .iter()
                .all(|change| change.class == ChangeClass::Additive)
        );
        assert!(plan.changes.iter().any(|change| matches!(
            &change.kind,
            SchemaChangeKind::AdoptEntityId { entity, from_id, to_id }
                if entity == "note" && from_id == "entity:note" && to_id == "entity:note-core"
        )));
        assert!(plan.changes.iter().any(|change| matches!(
            &change.kind,
            SchemaChangeKind::AdoptFieldId { entity, field, from_id, to_id }
                if entity == "note"
                    && field == "title"
                    && from_id == "field:note.title"
                    && to_id == "field:title-core"
        )));
        assert!(!plan.changes.iter().any(|change| matches!(
            change.kind,
            SchemaChangeKind::DropEntity { .. }
                | SchemaChangeKind::CreateEntity { .. }
                | SchemaChangeKind::DropField { .. }
        )));
        assert!(
            plan.to_json()["changes"]
                .as_array()
                .unwrap()
                .iter()
                .any(|change| change["kind"] == "adopt_entity_id"
                    && change["detail"] == "entity:note -> entity:note-core")
        );

        storage
            .apply_schema_plan(plan, ApplyOptions::default())
            .await
            .unwrap();
        let stored = storage.get("note", record.id).await.unwrap().unwrap();
        assert_eq!(
            stored.fields.get("title"),
            Some(&DataValue::String("Hello".to_string()))
        );
        assert_eq!(
            stored.fields.get("body"),
            Some(&DataValue::String("World".to_string()))
        );
    });
}
