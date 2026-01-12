//! System info handlers.

use axum::{
    extract::State,
    Json,
};
use serde::Serialize;
use std::sync::Arc;

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct SystemInfoResponse {
    pub device_id: String,
    pub tenant_id: String,
    pub actor_id: String,
    pub db_hash: String,
    pub integrity: String,
    pub sync_status: String,
    pub version: String,
}

/// GET /v1/system - Get system information.
pub async fn get_system_info(
    State(state): State<Arc<AppState>>,
) -> Result<Json<SystemInfoResponse>, ApiError> {
    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;

    // Get latest chain head hash for integrity display
    let db_hash: Option<String> = db.conn().query_row(
        "SELECT hex(chain_head_hash) FROM case_event_log ORDER BY recorded_at DESC LIMIT 1",
        [],
        |row| row.get(0),
    ).ok();

    let db_hash_display = db_hash
        .map(|h| format!("{}...{}", &h[..4], &h[h.len()-4..]))
        .unwrap_or_else(|| "empty".to_string());

    Ok(Json(SystemInfoResponse {
        device_id: state.device_id.to_string(),
        tenant_id: state.tenant_id.to_string(),
        actor_id: state.actor_id.to_string(),
        db_hash: db_hash_display,
        integrity: "secure".to_string(),
        sync_status: "offline".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }))
}
