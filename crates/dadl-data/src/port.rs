use crate::capabilities::{PoolStats, StorageCapabilities};
use crate::error::DataError;
use crate::query::{Page, PageRequest, Query};
use crate::record::{NewRecord, Record, RecordId, RecordPatch};
use crate::schema::{ApplyOptions, MigrationRecord, SchemaPlan, SchemaState};
use crate::workflow::{NewWorkflowAuditEntry, WorkflowAuditEntry};
use async_trait::async_trait;

/// Storage keys used to persist revoked bearer tokens by hash and/or `jti`.
pub fn revocation_keys(token_hash: &str, token_id: Option<&str>) -> Vec<String> {
    let mut keys = vec![format!("h:{token_hash}")];
    if let Some(id) = token_id {
        keys.push(format!("j:{id}"));
    }
    keys
}

/// Provider-neutral logical storage port.
#[async_trait]
pub trait StoragePort: Send {
    fn capabilities(&self) -> StorageCapabilities;

    /// Plugin provider descriptors implemented by this adapter (`storage:memory`,
    /// `storage:postgres`, ...). Empty for custom/legacy adapters.
    fn provider_ids(&self) -> &'static [&'static str] {
        &[]
    }

    /// Optional connection-pool statistics for observability.
    fn pool_stats(&self) -> Option<PoolStats> {
        None
    }

    /// Optional shared token-bucket limiter. `Some(true)` allows and consumes one token,
    /// `Some(false)` denies without penalty, `None` means unsupported by this adapter.
    async fn take_rate_limit(
        &mut self,
        bucket: &str,
        capacity: f64,
        refill_per_second: f64,
    ) -> Result<Option<bool>, DataError> {
        let _ = (bucket, capacity, refill_per_second);
        Ok(None)
    }

    /// Optional independent session sharing the adapter's pool/metadata. Returning
    /// `None` keeps exclusive runtime locking around this storage instance.
    fn open_session(&self) -> Option<Box<dyn StoragePort>> {
        None
    }

    /// Optional transaction-scoped maintenance coordination lock. `Ok(false)` means
    /// another transaction/session holds the named lock. Adapters without shared
    /// coordination return `Ok(true)` by default.
    async fn try_acquire_maintenance_lock(&mut self, lock_name: &str) -> Result<bool, DataError> {
        let _ = lock_name;
        Ok(true)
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

    /// Check whether a token hash or `jti` has been durably revoked.
    async fn is_token_revoked(
        &mut self,
        token_hash: &str,
        token_id: Option<&str>,
    ) -> Result<bool, DataError> {
        let _ = (token_hash, token_id);
        Ok(false)
    }

    /// Durably revoke a token hash and/or `jti`. Adapters with transactions require
    /// an active transaction.
    async fn revoke_token(
        &mut self,
        token_hash: &str,
        token_id: Option<&str>,
    ) -> Result<(), DataError> {
        let _ = (token_hash, token_id);
        Ok(())
    }
}
