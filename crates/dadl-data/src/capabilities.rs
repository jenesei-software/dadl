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
}
