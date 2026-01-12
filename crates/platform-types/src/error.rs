//! Platform error types.

use thiserror::Error;

/// Platform-level errors.
#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("Tenant not found: {0}")]
    TenantNotFound(String),

    #[error("User not found: {0}")]
    UserNotFound(String),

    #[error("Case not found: {0}")]
    CaseNotFound(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Share link not found or expired")]
    ShareLinkNotFound,

    #[error("Share link expired")]
    ShareLinkExpired,

    #[error("Share link revoked")]
    ShareLinkRevoked,

    #[error("Invalid password")]
    InvalidPassword,

    #[error("Max views exceeded")]
    MaxViewsExceeded,

    #[error("Plan limit exceeded: {0}")]
    PlanLimitExceeded(String),

    #[error("Invalid request: {0}")]
    InvalidRequest(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl PlatformError {
    pub fn permission_denied(msg: impl Into<String>) -> Self {
        Self::PermissionDenied(msg.into())
    }

    pub fn plan_limit(msg: impl Into<String>) -> Self {
        Self::PlanLimitExceeded(msg.into())
    }

    pub fn invalid_request(msg: impl Into<String>) -> Self {
        Self::InvalidRequest(msg.into())
    }
}
