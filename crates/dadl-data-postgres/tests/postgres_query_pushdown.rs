use dadl_data::{
    ApplyOptions, ComparisonOperator, DataError, DataValue, Filter, NewRecord, PageRequest, Query,
    QueryPolicy, SchemaPlanner, Sort, SortDirection, StoragePort,
};
use dadl_data_postgres::PostgresStorage;
use dadl_model::{ApplicationMeta, ApplicationModel, EntityModel, FieldModel, FieldType};
use std::collections::BTreeMap;
use uuid::Uuid;

fn field(id: &str, field_type: FieldType) -> FieldModel {
    FieldModel::new(id, field_type)
}

fn model(app_id: &str) -> ApplicationModel {
    let mut user_name = field("field:user.name", FieldType::String);
    user_name.required = true;
    let user = EntityModel {
        id: "entity:user".to_string(),
        fields: BTreeMap::from([("name".to_string(), user_name)]),
    };
    let mut title = field("field:issue.title", FieldType::String);
    title.required = true;
    let mut priority = field("field:issue.priority", FieldType::Integer);
    priority.required = true;
    let mut assignee = field("field:issue.assignee", FieldType::Reference);
    assignee.target = Some("user".to_string());
    let mut doubled = field("field:issue.doubled", FieldType::Integer);
    doubled.computed = Some("priority * 2".to_string());
    let mut assignee_name = field("field:issue.assignee_name", FieldType::String);
    assignee_name.computed = Some("assignee.name".to_string());
    let mut display = field("field:issue.display", FieldType::String);
    display.computed = Some("concat(title, \":\", coalesce(assignee_name, \"none\"))".to_string());
    let issue = EntityModel {
        id: "entity:issue".to_string(),
        fields: BTreeMap::from([
            ("title".to_string(), title),
            ("priority".to_string(), priority),
            ("assignee".to_string(), assignee),
            ("doubled".to_string(), doubled),
            ("assignee_name".to_string(), assignee_name),
            ("display".to_string(), display),
        ]),
    };
    ApplicationModel {
        version: 1,
        application: ApplicationMeta {
            id: app_id.to_string(),
            name: "Query Pushdown".to_string(),
        },
        entities: BTreeMap::from([("user".to_string(), user), ("issue".to_string(), issue)]),
        permissions: None,
        workflows: BTreeMap::new(),
        views: None,

        plugins: Vec::new(),
        plugin_lock: None,
    }
}

#[tokio::test]
async fn postgres_computed_queries_and_policy_pushdown() {
    let url = match std::env::var("DADL_TEST_DATABASE_URL") {
        Ok(value) if !value.trim().is_empty() => value,
        _ => {
            eprintln!("skipping postgres query pushdown test: DADL_TEST_DATABASE_URL is not set");
            return;
        }
    };
    let app_id = format!("qp-{}", Uuid::new_v4().simple());
    let mut storage = PostgresStorage::connect(&url, &app_id)
        .await
        .expect("connect postgres");
    storage
        .apply_schema_plan(
            SchemaPlanner::plan(None, &model(&app_id)),
            ApplyOptions::default(),
        )
        .await
        .expect("apply schema");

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
    let bob = storage
        .insert(
            "user",
            NewRecord::new(BTreeMap::from([(
                "name".to_string(),
                DataValue::String("Bob".to_string()),
            )])),
        )
        .await
        .unwrap();
    let mut ids = Vec::new();
    for (title, priority, assignee) in [
        ("Beta", 3, Some(alice.id)),
        ("Alpha", 1, Some(bob.id)),
        ("Gamma", 2, None),
    ] {
        let mut fields = BTreeMap::from([
            ("title".to_string(), DataValue::String(title.to_string())),
            ("priority".to_string(), DataValue::Integer(priority)),
        ]);
        if let Some(assignee) = assignee {
            fields.insert("assignee".to_string(), DataValue::Uuid(assignee));
        }
        ids.push(
            storage
                .insert("issue", NewRecord::new(fields))
                .await
                .unwrap()
                .id,
        );
    }
    storage.commit_transaction().await.unwrap();

    let filtered = storage
        .query(
            "issue",
            &Query::new(PageRequest::new(10, 0)).with_filter(Filter::Compare {
                field: "doubled".to_string(),
                operator: ComparisonOperator::Eq,
                value: DataValue::Integer(6),
            }),
        )
        .await
        .expect("computed filter");
    assert_eq!(filtered.total, 1);
    assert_eq!(filtered.items[0].id, ids[0]);

    let display = storage
        .query(
            "issue",
            &Query::new(PageRequest::new(10, 0)).with_filter(Filter::Compare {
                field: "display".to_string(),
                operator: ComparisonOperator::Eq,
                value: DataValue::String("Gamma:none".to_string()),
            }),
        )
        .await
        .expect("computed reference filter");
    assert_eq!(display.total, 1);
    assert_eq!(display.items[0].id, ids[2]);

    let null_filtered = storage
        .query(
            "issue",
            &Query::new(PageRequest::new(10, 0)).with_filter(Filter::IsNull {
                field: "assignee_name".to_string(),
                is_null: true,
            }),
        )
        .await
        .expect("computed null filter");
    assert_eq!(null_filtered.total, 1);
    assert_eq!(null_filtered.items[0].id, ids[2]);

    let sorted = storage
        .query(
            "issue",
            &Query::new(PageRequest::new(2, 1)).with_sort(vec![
                Sort {
                    field: "doubled".to_string(),
                    direction: SortDirection::Desc,
                },
                Sort::asc("title"),
            ]),
        )
        .await
        .expect("computed sort");
    assert_eq!(sorted.total, 3);
    assert_eq!(sorted.items.len(), 2);
    assert_eq!(sorted.items[0].id, ids[2]);
    assert_eq!(sorted.items[1].id, ids[1]);

    let nulls_first = storage
        .query(
            "issue",
            &Query::new(PageRequest::new(10, 0)).with_sort(vec![Sort::asc("assignee_name")]),
        )
        .await
        .expect("null ordering");
    assert_eq!(nulls_first.items[0].id, ids[2]);
    assert_eq!(nulls_first.items[1].id, ids[0]);

    let visible = storage
        .query(
            "issue",
            &Query::new(PageRequest::new(1, 0))
                .with_policy(QueryPolicy {
                    expression: "actor.role == \"admin\" || assignee.id == actor.id".to_string(),
                    actor_id: Some(alice.id),
                    actor_role: Some("member".to_string()),
                })
                .with_sort(vec![Sort::asc("title")]),
        )
        .await
        .expect("policy query");
    assert_eq!(visible.total, 1);
    assert_eq!(visible.items[0].id, ids[0]);

    let admin = storage
        .query(
            "issue",
            &Query::new(PageRequest::new(2, 1)).with_policy(QueryPolicy {
                expression: "actor.role == \"admin\"".to_string(),
                actor_id: Some(Uuid::new_v4()),
                actor_role: Some("admin".to_string()),
            }),
        )
        .await
        .expect("admin policy query");
    assert_eq!(admin.total, 3);
    assert_eq!(admin.items.len(), 2);

    let invalid = storage
        .query(
            "issue",
            &Query::new(PageRequest::new(10, 0)).with_policy(QueryPolicy {
                expression: "title".to_string(),
                actor_id: Some(alice.id),
                actor_role: Some("admin".to_string()),
            }),
        )
        .await
        .expect_err("non-boolean policy must fail");
    assert!(matches!(invalid, DataError::InvalidQuery { .. }));
}
