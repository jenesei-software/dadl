use dadl_data::{
    ApplyOptions, DataValue, InMemoryStorage, NewRecord, NewWorkflowAuditEntry, PageRequest,
    SchemaPlanner, StoragePort,
};
use dadl_model::{ApplicationMeta, ApplicationModel, EntityModel, FieldModel, FieldType};
use std::collections::BTreeMap;

#[test]
fn memory_audit_retention_prunes_by_cutoff() {
    pollster::block_on(async {
        let mut title = FieldModel::new("field:note.title", FieldType::String);
        title.required = true;
        let model = ApplicationModel {
            version: 1,
            application: ApplicationMeta {
                id: "audit-retention".to_string(),
                name: "Audit Retention".to_string(),
            },
            entities: BTreeMap::from([(
                "note".to_string(),
                EntityModel {
                    id: "entity:note".to_string(),
                    fields: BTreeMap::from([("title".to_string(), title)]),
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
        let note = storage
            .insert(
                "note",
                NewRecord::new(BTreeMap::from([(
                    "title".to_string(),
                    DataValue::String("One".to_string()),
                )])),
            )
            .await
            .unwrap();
        storage
            .append_workflow_audit(NewWorkflowAuditEntry {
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
    });
}
