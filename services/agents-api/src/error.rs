//! Error types for the agents API.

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

impl From<platform_agents::service::AgentError> for ApiError {
    fn from(err: platform_agents::service::AgentError) -> Self {
        match err {
            platform_agents::service::AgentError::NotFound => Self::not_found("Agent run not found"),
            platform_agents::service::AgentError::InvalidState(msg) => Self::bad_request(msg),
            platform_agents::service::AgentError::ToolNotAllowed(msg) => Self::bad_request(msg),
            platform_agents::service::AgentError::BudgetExceeded => Self::bad_request("Token budget exceeded"),
        }
    }
}
