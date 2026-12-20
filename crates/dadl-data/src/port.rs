use crate::capabilities::StorageCapabilities;
use crate::error::DataError;
use crate::query::{Page, PageRequest, Query};
use crate::record::{NewRecord, Record, RecordId, RecordPatch};
use crate::schema::{ApplyOptions, MigrationRecord, SchemaPlan, SchemaState};
use crate::workflow::{NewWorkflowAuditEntry, WorkflowAuditEntry};
use async_trait::async_trait;

/// Provider-neutral logical storage port.
#[async_trait]
pub trait StoragePort: Send {
    fn capabilities(&self) -> StorageCapabilities;

    /// Optional independent session sharing the adapter's pool/metadata. Returning
    /// `None` keeps exclusive runtime locking around this storage instance.
    fn open_session(&self) -> Option<Box<dyn StoragePort>> {
        None
    }

    async fn schema_state(&self) -> Result<SchemaState, DataError>;

    async fn apply_schema_plan(
        &mut self,
        plan: SchemaPlan,
        options: ApplyOptions,
    ) -> Result<MigrationRecord, DataError>;

    async fn begin_transaction(&mut self) -> Result<(), DataError>;

    async fn commit_transaction(&mut self) -> Result<(), DataError>;

    async fn rollback_transaction(&mut self) -> Result<(), DataError>;

    async fn insert(&mut self, entity: &str, record: NewRecord) -> Result<Record, DataError>;

    async fn get(&mut self, entity: &str, id: RecordId) -> Result<Option<Record>, DataError>;

    async fn update(
        &mut self,
        entity: &str,
        id: RecordId,
        expected_version: i64,
        patch: RecordPatch,
    ) -> Result<Record, DataError>;

    async fn delete(
        &mut self,
        entity: &str,
        id: RecordId,
        expected_version: i64,
    ) -> Result<(), DataError>;

    async fn query(&mut self, entity: &str, query: &Query) -> Result<Page<Record>, DataError>;

    async fn append_workflow_audit(
        &mut self,
        entry: NewWorkflowAuditEntry,
    ) -> Result<WorkflowAuditEntry, DataError>;

    async fn workflow_history(
        &mut self,
        entity: &str,
        record_id: RecordId,
        page: PageRequest,
    ) -> Result<Page<WorkflowAuditEntry>, DataError>;

    /// Delete workflow audit entries older than `older_than_days` and return the
    /// number removed. Adapters without retention support return `UnsupportedCapability`.
    async fn prune_workflow_audit(&mut self, older_than_days: u32) -> Result<usize, DataError> {
        let _ = older_than_days;
        Err(DataError::UnsupportedCapability {
            capability: "workflow audit retention".to_string(),
        })
    }
}
