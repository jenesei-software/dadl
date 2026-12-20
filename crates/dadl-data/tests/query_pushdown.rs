use dadl_data::{
    ApplyOptions, ComparisonOperator, DataValue, Filter, InMemoryStorage, NewRecord, PageRequest,
    Query, QueryPolicy, SchemaPlanner, Sort, SortDirection, StoragePort,
};
use dadl_model::{ApplicationMeta, ApplicationModel, EntityModel, FieldModel, FieldType};
use std::collections::BTreeMap;
use uuid::Uuid;

fn field(id: &str, field_type: FieldType) -> FieldModel {
    FieldModel::new(id, field_type)
}

fn model() -> ApplicationModel {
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
            id: "query-pushdown".to_string(),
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

#[test]
fn memory_computed_queries_and_policy_pushdown() {
    pollster::block_on(async {
        let model = model();
        let mut storage = InMemoryStorage::new();
        storage
            .apply_schema_plan(SchemaPlanner::plan(None, &model), ApplyOptions::default())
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
            .unwrap();
        assert_eq!(filtered.total, 1);
        assert_eq!(filtered.items[0].id, ids[0]);

        let null_filtered = storage
            .query(
                "issue",
                &Query::new(PageRequest::new(10, 0)).with_filter(Filter::IsNull {
                    field: "assignee_name".to_string(),
                    is_null: true,
                }),
            )
            .await
            .unwrap();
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
            .unwrap();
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
            .unwrap();
        assert_eq!(nulls_first.items[0].id, ids[2]);
        assert_eq!(nulls_first.items[1].id, ids[0]);

        let policy = QueryPolicy {
            expression: "actor.role == \"admin\" || assignee.id == actor.id".to_string(),
            actor_id: Some(alice.id),
            actor_role: Some("member".to_string()),
        };
        let visible = storage
            .query(
                "issue",
                &Query::new(PageRequest::new(1, 0))
                    .with_policy(policy.clone())
                    .with_sort(vec![Sort::asc("title")]),
            )
            .await
            .unwrap();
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
            .unwrap();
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
            .unwrap_err();
        assert!(matches!(invalid, dadl_data::DataError::InvalidQuery { .. }));

        let wrong_type = storage
            .query(
                "issue",
                &Query::new(PageRequest::new(10, 0)).with_filter(Filter::Compare {
                    field: "doubled".to_string(),
                    operator: ComparisonOperator::Eq,
                    value: DataValue::String("six".to_string()),
                }),
            )
            .await
            .unwrap_err();
        assert!(matches!(
            wrong_type,
            dadl_data::DataError::InvalidQuery { .. }
        ));
    });
}
