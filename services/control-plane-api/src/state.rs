//! Application state for the control plane API.

use std::sync::Arc;
use platform_core::{AuditService, AuthzService, UsageService, DbPool, DbResult, SharedState};

/// Shared application state.
#[derive(Clone)]
pub struct AppState {
    pub db: Option<Arc<DbPool>>,
    pub audit: Arc<AuditService>,
    pub authz: Arc<AuthzService>,
    pub usage: Arc<UsageService>,
}

impl AppState {
    /// Create state without database (for testing or local-only mode).
    pub fn new() -> Self {
        Self {
            db: None,
            audit: Arc::new(AuditService::new()),
            authz: Arc::new(AuthzService::new()),
            usage: Arc::new(UsageService::new()),
        }
    }

    /// Create state from SharedState (with database pool).
    pub fn from_shared(shared: SharedState) -> Self {
        Self {
            db: Some(shared.db),
            audit: shared.audit,
            authz: shared.authz,
            usage: shared.usage,
        }
    }

    /// Create state from environment (connects to database).
    #[cfg(feature = "postgres")]
    pub async fn from_env() -> DbResult<Self> {
        let shared = SharedState::from_env().await?;
        Ok(Self::from_shared(shared))
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
