use crate::capabilities::StorageCapabilities;
use crate::error::DataError;
use crate::query::{Page, Query};
use crate::record::{NewRecord, Record, RecordId, RecordPatch};
use crate::schema::{ApplyOptions, MigrationRecord, SchemaPlan, SchemaState};
use async_trait::async_trait;

/// Provider-neutral logical storage port.
#[async_trait]
pub trait StoragePort: Send {
    fn capabilities(&self) -> StorageCapabilities;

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
}
