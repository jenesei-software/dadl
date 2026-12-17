use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use dadl_data::{ConstraintKind, DataError};
use dadl_model::Diagnostic;
use serde_json::json;
use std::fmt;

/// Startup/configuration error for the runtime.
#[derive(Debug)]
pub enum RuntimeError {
    Io(String),
    InvalidModel(Vec<Diagnostic>),
    Storage(DataError),
    Computed(String),
    Config(String),
    Bind(String),
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) => write!(formatter, "I/O error: {message}"),
            Self::InvalidModel(diagnostics) => {
                let messages: Vec<String> = diagnostics
                    .iter()
                    .map(|diagnostic| format!("{}: {}", diagnostic.path, diagnostic.message))
                    .collect();
                write!(formatter, "invalid DADL model: {}", messages.join("; "))
            }
            Self::Storage(error) => write!(formatter, "storage error: {error}"),
            Self::Computed(message) => write!(formatter, "computed field error: {message}"),
            Self::Config(message) => write!(formatter, "configuration error: {message}"),
            Self::Bind(message) => write!(formatter, "bind error: {message}"),
        }
    }
}

impl std::error::Error for RuntimeError {}

/// HTTP API error rendered as `{ "error": { "code", "message" } }`.
#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: String,
    pub message: String,
}

impl ApiError {
    pub fn new(status: StatusCode, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
        }
    }

    pub fn bad_request(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, message)
    }

    pub fn invalid_query(message: impl Into<String>) -> Self {
        Self::bad_request("INVALID_QUERY", message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(StatusCode::NOT_FOUND, "NOT_FOUND", message)
    }

    pub fn unauthenticated(message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "UNAUTHENTICATED", message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, "FORBIDDEN", message)
    }

    pub fn invalid_transition(message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, "INVALID_TRANSITION", message)
    }

    pub fn workflow_violation(message: impl Into<String>) -> Self {
        Self::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "WORKFLOW_VIOLATION",
            message,
        )
    }

    pub fn rate_limited(message: impl Into<String>) -> Self {
        Self::new(StatusCode::TOO_MANY_REQUESTS, "RATE_LIMITED", message)
    }

    pub fn computed(message: impl Into<String>) -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "COMPUTED_EVALUATION_ERROR",
            message,
        )
    }

    pub fn from_data_error(error: DataError) -> Self {
        match error {
            DataError::NotFound { entity, id } => Self::not_found(match id {
                Some(id) => format!("record `{entity}` `{id}` was not found"),
                None => format!("entity `{entity}` was not found"),
            }),
            DataError::ConstraintViolation { kind, message } => match kind {
                ConstraintKind::Unique => {
                    Self::new(StatusCode::CONFLICT, "UNIQUE_VIOLATION", message)
                }
                ConstraintKind::ForeignKey => {
                    Self::new(StatusCode::CONFLICT, "FOREIGN_KEY_VIOLATION", message)
                }
                ConstraintKind::NotNull => Self::new(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    "NOT_NULL_VIOLATION",
                    message,
                ),
                ConstraintKind::Check => {
                    Self::new(StatusCode::UNPROCESSABLE_ENTITY, "CHECK_VIOLATION", message)
                }
            },
            DataError::ConcurrencyConflict { .. } => Self::new(
                StatusCode::CONFLICT,
                "CONCURRENCY_CONFLICT",
                error_message(&error),
            ),
            DataError::InvalidQuery { message } => Self::invalid_query(message),
            DataError::UnsupportedCapability { capability } => Self::new(
                StatusCode::NOT_IMPLEMENTED,
                "UNSUPPORTED_CAPABILITY",
                format!("unsupported capability: {capability}"),
            ),
            DataError::SchemaConflict { message } => Self::bad_request("SCHEMA_CONFLICT", message),
            DataError::MigrationRequired { message } => {
                Self::new(StatusCode::CONFLICT, "MIGRATION_REQUIRED", message)
            }
            DataError::AdapterFailure { message } => Self::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "ADAPTER_FAILURE",
                message,
            ),
        }
    }

    pub fn from_runtime(error: RuntimeError) -> Self {
        match error {
            RuntimeError::Storage(error) => Self::from_data_error(error),
            RuntimeError::Computed(message) => Self::computed(message),
            other => Self::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "RUNTIME_ERROR",
                other.to_string(),
            ),
        }
    }
}

fn error_message(error: &DataError) -> String {
    error.to_string()
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ApiError {}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({
            "error": {
                "code": self.code,
                "message": self.message,
            }
        });
        (self.status, Json(body)).into_response()
    }
}
