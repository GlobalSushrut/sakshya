//! Application state for the agents API.

use std::sync::Arc;
use platform_core::{AuditService, UsageService, DbPool, DbResult, SharedState};
use platform_agents::AgentService;

#[derive(Clone)]
pub struct AppState {
    pub db: Option<Arc<DbPool>>,
    pub agents: Arc<AgentService>,
}

impl AppState {
    pub fn new() -> Self {
        let audit = Arc::new(AuditService::new());
        let usage = Arc::new(UsageService::new());
        Self {
            db: None,
            agents: Arc::new(AgentService::new(audit, usage)),
        }
    }

    pub fn from_shared(shared: SharedState) -> Self {
        Self {
            db: Some(shared.db),
            agents: Arc::new(AgentService::new(shared.audit, shared.usage)),
        }
    }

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
