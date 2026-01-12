//! Release handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::error::ApiError;
use crate::state::AppState;
use sakshya_kernel::commands::RecordReleaseCommand;
use sakshya_types::{CaseId, VersionId};

#[derive(Debug, Deserialize)]
pub struct RecordReleaseRequest {
    pub version_id: String,
    pub seal_hash: String,
    pub recipient: String,
    pub method: String,
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RecordReleaseResponse {
    pub release_id: String,
    pub event_id: String,
}

/// POST /v1/cases/:case_id/releases - Record a release/handoff.
pub async fn record_release(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
    Json(req): Json<RecordReleaseRequest>,
) -> Result<Json<RecordReleaseResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;
    let version_id = VersionId::parse(&req.version_id)
        .map_err(|_| ApiError::bad_request("Invalid version ID format"))?;

    // Parse seal hash from hex
    let seal_bytes = hex::decode(&req.seal_hash)
        .map_err(|_| ApiError::bad_request("Invalid seal hash format"))?;
    let hash_array: [u8; 32] = seal_bytes.try_into()
        .map_err(|_| ApiError::bad_request("Seal hash must be 32 bytes"))?;
    let seal_hash = sakshya_types::Blake3Hash::from_bytes(hash_array);

    let mut db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let ctx = state.append_context();

    let mut cmd = RecordReleaseCommand::new(
        case_id,
        version_id,
        seal_hash,
        &req.recipient,
        &req.method,
    );

    if let Some(ref reference) = req.reference {
        cmd = cmd.with_reference(reference);
    }

    let tx = db.transaction().map_err(|e| ApiError::internal(e.to_string()))?;
    let (release_id, event) = cmd.execute(&tx, &ctx)?;
    tx.commit().map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(RecordReleaseResponse {
        release_id: release_id.to_string(),
        event_id: event.event_id.to_string(),
    }))
}
