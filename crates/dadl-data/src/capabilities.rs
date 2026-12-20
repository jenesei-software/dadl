use crate::error::DataError;
use dadl_model::ApplicationModel;
use std::collections::BTreeSet;

/// Transaction isolation levels an adapter can advertise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum IsolationLevel {
    ReadCommitted,
    RepeatableRead,
    Serializable,
}

/// Logical filter operators an adapter can advertise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FilterOperator {
    Eq,
    Ne,
    Lt,
    Lte,
    Gt,
    Gte,
    In,
    IsNull,
}

/// Classification of a schema-plan change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChangeClass {
    Additive,
    Backfill,
    Destructive,
}

/// Optional connection-pool statistics exposed by pooled adapters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PoolStats {
    pub size: usize,
    pub available: usize,
    pub max_size: usize,
    pub waiting: usize,
}

/// Structured descriptor of the capabilities implemented by a storage adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StorageCapabilities {
    pub transactions: bool,
    pub isolation_levels: BTreeSet<IsolationLevel>,
    pub transactional_ddl: bool,
    pub json_extension: bool,
    pub filter_operators: BTreeSet<FilterOperator>,
    pub sort: bool,
    pub pagination: bool,
    pub optimistic_concurrency: bool,
    pub schema_change_classes: BTreeSet<ChangeClass>,
    /// Whether the adapter stores explicitly materialized computed fields physically.
    pub materialized_computed_fields: bool,
}

impl StorageCapabilities {
    /// Reject a model requiring materialized computed fields when unsupported.
    pub fn require_materialized_computed_fields(
        &self,
        model: &ApplicationModel,
    ) -> Result<(), DataError> {
        let needs_materialization = model.entities.values().any(|entity| {
            entity
                .fields
                .values()
                .any(|field| field.is_materialized_computed())
        });
        if needs_materialization && !self.materialized_computed_fields {
            return Err(DataError::UnsupportedCapability {
                capability: "materialized computed fields".to_string(),
            });
        }
        Ok(())
    }
}
