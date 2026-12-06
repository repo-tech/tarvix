//! Error types for TARVIX.
//!
//! Uses `thiserror` for structured error definitions. All framework errors
//! flow through `TarvixError`, which can be converted to/from `anyhow::Error`
//! at application boundaries.

use thiserror::Error;

/// The top-level error type for all TARVIX framework operations.
#[derive(Debug, Error)]
pub enum TarvixError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("routing error: {0}")]
    Routing(String),

    #[error("HTTP error: {0}")]
    Http(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("serialization error: {0}")]
    Serialization(String),

    #[error("database error: {0}")]
    Database(String),

    #[error("ORM error: {0}")]
    Orm(String),

    #[error("migration error: {0}")]
    Migration(String),

    #[error("authentication error: {0}")]
    Auth(String),

    #[error("authorization error: {0}")]
    Authorization(String),

    #[error("dependency injection error: {0}")]
    Di(String),

    #[error("task queue error: {0}")]
    Task(String),

    #[error("Python bridge error: {0}")]
    PythonBridge(String),

    #[error("internal error: {0}")]
    Internal(String),

    #[error("not found: {0}")]
    NotFound(String),
}

/// Convenient result type alias.
pub type TarvixResult<T> = Result<T, TarvixError>;

impl From<String> for TarvixError {
    fn from(s: String) -> Self {
        TarvixError::Internal(s)
    }
}

impl From<&str> for TarvixError {
    fn from(s: &str) -> Self {
        TarvixError::Internal(s.to_string())
    }
}

impl From<std::io::Error> for TarvixError {
    fn from(e: std::io::Error) -> Self {
        TarvixError::Internal(format!("IO error: {}", e))
    }
}
