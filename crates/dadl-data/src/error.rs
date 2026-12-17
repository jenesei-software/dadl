use std::fmt;
use uuid::Uuid;

/// Stable kind of a constraint violation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintKind {
    Unique,
    ForeignKey,
    NotNull,
    Check,
}

/// Stable logical error taxonomy for the storage port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataError {
    NotFound {
        entity: String,
        id: Option<Uuid>,
    },
    ConstraintViolation {
        kind: ConstraintKind,
        message: String,
    },
    ConcurrencyConflict {
        entity: String,
        id: Uuid,
        expected_version: i64,
        actual_version: Option<i64>,
    },
    InvalidQuery {
        message: String,
    },
    UnsupportedCapability {
        capability: String,
    },
    SchemaConflict {
        message: String,
    },
    MigrationRequired {
        message: String,
    },
    AdapterFailure {
        message: String,
    },
}

impl DataError {
    pub(crate) fn constraint(kind: ConstraintKind, message: impl Into<String>) -> Self {
        Self::ConstraintViolation {
            kind,
            message: message.into(),
        }
    }

    pub(crate) fn invalid_query(message: impl Into<String>) -> Self {
        Self::InvalidQuery {
            message: message.into(),
        }
    }

    pub(crate) fn schema_conflict(message: impl Into<String>) -> Self {
        Self::SchemaConflict {
            message: message.into(),
        }
    }

    pub(crate) fn unsupported(capability: impl Into<String>) -> Self {
        Self::UnsupportedCapability {
            capability: capability.into(),
        }
    }

    pub(crate) fn adapter_failure(message: impl Into<String>) -> Self {
        Self::AdapterFailure {
            message: message.into(),
        }
    }
}

impl fmt::Display for DataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { entity, id } => match id {
                Some(id) => write!(formatter, "record `{entity}` with id `{id}` was not found"),
                None => write!(formatter, "entity `{entity}` was not found"),
            },
            Self::ConstraintViolation { kind, message } => {
                write!(formatter, "constraint violation ({kind:?}): {message}")
            }
            Self::ConcurrencyConflict {
                entity,
                id,
                expected_version,
                actual_version,
            } => write!(
                formatter,
                "concurrency conflict for `{entity}` `{id}`: expected version {expected_version}, actual {actual_version:?}"
            ),
            Self::InvalidQuery { message } => write!(formatter, "invalid query: {message}"),
            Self::UnsupportedCapability { capability } => {
                write!(formatter, "unsupported capability: {capability}")
            }
            Self::SchemaConflict { message } => write!(formatter, "schema conflict: {message}"),
            Self::MigrationRequired { message } => {
                write!(formatter, "migration required: {message}")
            }
            Self::AdapterFailure { message } => write!(formatter, "adapter failure: {message}"),
        }
    }
}

impl std::error::Error for DataError {}
