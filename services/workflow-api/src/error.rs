//! Error types for the workflow API.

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

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            code: "forbidden".to_string(),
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

impl From<platform_workflows::service::WorkflowError> for ApiError {
    fn from(err: platform_workflows::service::WorkflowError) -> Self {
        match err {
            platform_workflows::service::WorkflowError::NotFound => Self::not_found("Workflow not found"),
            platform_workflows::service::WorkflowError::Inactive => Self::bad_request("Workflow is inactive"),
            platform_workflows::service::WorkflowError::ApprovalNotFound => Self::not_found("Approval not found"),
            platform_workflows::service::WorkflowError::NotAuthorized => Self::forbidden("Not authorized"),
            platform_workflows::service::WorkflowError::InvalidState(msg) => Self::bad_request(msg),
        }
    }
}
