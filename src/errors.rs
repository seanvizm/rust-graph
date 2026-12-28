use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("Scylla execution error: {0}")]
    ScyllaExecutionError(#[from] scylla::errors::ExecutionError),

    #[error("Scylla prepare error: {0}")]
    ScyllaPrepareError(#[from] scylla::errors::PrepareError),

    #[error("Scylla keyspace error: {0}")]
    ScyllaKeyspaceError(#[from] scylla::errors::UseKeyspaceError),

    #[error("Scylla session error: {0}")]
    ScyllaSessionError(#[from] scylla::errors::NewSessionError),

    #[error("JSON serialization error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("Column not found: {0}")]
    ColumnNotFound(String),

    #[error("Invalid column type")]
    InvalidColumnType,

    #[error("Invalid timestamp")]
    InvalidTimestamp,

    #[error("Connection failed")]
    ConnectionFailed,
}

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("Database error: {0}")]
    Database(#[from] DatabaseError),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Unauthorized: {0}")]
    #[allow(dead_code)]
    Unauthorized(String),

    // #[error("Internal server error: {0}")]
    // InternalError(String),
    #[error("Validation error: {0}")]
    ValidationError(String),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error_message): (StatusCode, String) = match self {
            ApiError::Database(err) => {
                tracing::error!("Database error: {}", err);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".to_string(),
                )
            }
            ApiError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.to_string()),
            ApiError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.to_string()),
            ApiError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg.to_string()),
            // ApiError::InternalError(msg) => {
            //     tracing::error!("Internal error: {}", msg.to_string());
            //     (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            // }
            ApiError::ValidationError(msg) => (StatusCode::BAD_REQUEST, msg.to_string()),
        };

        let body = Json(json!({
            "success": false,
            "error": error_message,
        }));

        (status, body).into_response()
    }
}

// Result type alias for convenience
pub type ApiResult<T> = Result<T, ApiError>;
