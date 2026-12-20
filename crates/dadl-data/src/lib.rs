//! Provider-neutral logical storage port and in-memory conformance adapter for DADL.

mod capabilities;
mod error;
mod expression;
mod memory;
mod port;
mod query;
mod record;
mod schema;
mod schema_planner;
mod workflow;

pub use capabilities::{
    ChangeClass, FilterOperator, IsolationLevel, PoolStats, StorageCapabilities,
};
pub use error::{ConstraintKind, DataError};
pub use expression::{
    MaterializedFieldValues, computed_environment, evaluate_materialized_fields,
    evaluate_materialized_fields_for_records, policy_environment,
};
pub use memory::InMemoryStorage;
pub use port::{StoragePort, revocation_keys};
pub use query::{
    ComparisonOperator, Filter, Page, PageRequest, Query, QueryPolicy, Sort, SortDirection,
};
pub use record::{DataValue, NewRecord, Record, RecordId, RecordPatch};
pub use schema::{
    ApplyOptions, BackfillTransformation, FieldChange, MigrationRecord, MigrationStatus,
    SchemaChange, SchemaChangeKind, SchemaPlan, SchemaState,
};
pub use schema_planner::SchemaPlanner;
pub use workflow::{NewWorkflowAuditEntry, WorkflowAuditEntry};
