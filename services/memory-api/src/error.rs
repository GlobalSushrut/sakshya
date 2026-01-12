//! Error types for the memory API.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: String,
    pub message: String,
}

impl ApiError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            code: "bad_request".to_string(),
            message: message.into(),
        }
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            code: "not_found".to_string(),
            message: message.into(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = json!({
            "error": {
                "code": self.code,
                "message": self.message
            }
        });
        (self.status, Json(body)).into_response()
    }
}

impl From<platform_memory::service::MemoryError> for ApiError {
    fn from(err: platform_memory::service::MemoryError) -> Self {
        match err {
            platform_memory::service::MemoryError::IndexNotFound => Self::not_found("Index not found"),
            platform_memory::service::MemoryError::IndexNotReady => Self::bad_request("Index not ready"),
            platform_memory::service::MemoryError::IngestionFailed(msg) => Self::bad_request(msg),
        }
    }
}
