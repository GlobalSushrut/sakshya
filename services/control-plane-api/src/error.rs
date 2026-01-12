//! Error types for the control plane API.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// API error type.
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

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNAUTHORIZED,
            code: "unauthorized".to_string(),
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

    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            code: "internal_error".to_string(),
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

impl From<platform_types::PlatformError> for ApiError {
    fn from(err: platform_types::PlatformError) -> Self {
        match err {
            platform_types::PlatformError::TenantNotFound(_) => Self::not_found(err.to_string()),
            platform_types::PlatformError::UserNotFound(_) => Self::not_found(err.to_string()),
            platform_types::PlatformError::CaseNotFound(_) => Self::not_found(err.to_string()),
            platform_types::PlatformError::PermissionDenied(_) => Self::forbidden(err.to_string()),
            platform_types::PlatformError::ShareLinkNotFound => Self::not_found(err.to_string()),
            platform_types::PlatformError::ShareLinkExpired => Self::bad_request(err.to_string()),
            platform_types::PlatformError::ShareLinkRevoked => Self::bad_request(err.to_string()),
            platform_types::PlatformError::InvalidPassword => Self::unauthorized(err.to_string()),
            platform_types::PlatformError::MaxViewsExceeded => Self::bad_request(err.to_string()),
            platform_types::PlatformError::PlanLimitExceeded(_) => Self::bad_request(err.to_string()),
            platform_types::PlatformError::InvalidRequest(_) => Self::bad_request(err.to_string()),
            platform_types::PlatformError::Database(_) => Self::internal(err.to_string()),
            platform_types::PlatformError::Internal(_) => Self::internal(err.to_string()),
        }
    }
}
