//! Provider-neutral logical storage port and in-memory conformance adapter for DADL.

mod capabilities;
mod error;
mod memory;
mod port;
mod query;
mod record;
mod schema;
mod schema_planner;
mod workflow;

pub use capabilities::{ChangeClass, FilterOperator, IsolationLevel, StorageCapabilities};
pub use error::{ConstraintKind, DataError};
pub use memory::InMemoryStorage;
pub use port::StoragePort;
pub use query::{ComparisonOperator, Filter, Page, PageRequest, Query, Sort, SortDirection};
pub use record::{DataValue, NewRecord, Record, RecordId, RecordPatch};
pub use schema::{
    ApplyOptions, BackfillTransformation, FieldChange, MigrationRecord, MigrationStatus,
    SchemaChange, SchemaChangeKind, SchemaPlan, SchemaState,
};
pub use schema_planner::SchemaPlanner;
pub use workflow::{NewWorkflowAuditEntry, WorkflowAuditEntry};
