//! Event handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;
use std::sync::Arc;

use crate::error::ApiError;
use crate::state::AppState;
use sakshya_kernel::queries::get_events_for_case;
use sakshya_types::CaseId;

#[derive(Debug, Serialize)]
pub struct EventResponse {
    pub id: String,
    pub case_id: String,
    pub event_type: String,
    pub payload: serde_json::Value,
    pub recorded_at: String,
    pub recorded_by: String,
    pub recorded_device: String,
    pub prev_hash: String,
    pub event_hash: String,
    pub chain_head_hash: String,
    pub signature: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EventListResponse {
    pub events: Vec<EventResponse>,
    pub total: usize,
}

/// GET /v1/cases/:case_id/events - List all events for a case.
pub async fn list_events(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
) -> Result<Json<EventListResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let events = get_events_for_case(db.conn(), &case_id)?;

    let response = EventListResponse {
        total: events.len(),
        events: events
            .into_iter()
            .map(|e| {
                let payload_json = serde_json::to_value(&e.payload).unwrap_or(serde_json::Value::Null);
                let prev_hash = e
                    .prev_event_hash
                    .map(|h| hex::encode(h.as_bytes()))
                    .unwrap_or_else(|| "0".repeat(64));
                EventResponse {
                    id: e.event_id.to_string(),
                    case_id: e.case_id.to_string(),
                    event_type: e.event_type.to_string(),
                    payload: payload_json,
                    recorded_at: e.recorded_at.to_rfc3339(),
                    recorded_by: e.actor_id.to_string(),
                    recorded_device: e.device_id.to_string(),
                    prev_hash,
                    event_hash: hex::encode(e.event_hash.as_bytes()),
                    chain_head_hash: hex::encode(e.chain_head_hash.as_bytes()),
                    signature: e.signature.map(|s| s.to_hex()),
                }
            })
            .collect(),
    };

    Ok(Json(response))
}
