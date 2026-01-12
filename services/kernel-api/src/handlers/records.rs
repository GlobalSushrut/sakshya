//! Record handlers (notes, milestones, communications).

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::error::ApiError;
use crate::state::AppState;
use sakshya_kernel::commands::{
    AddNoteCommand, RecordCommunicationCommand, RecordEvidenceMetadataCommand, RecordMilestoneCommand,
};
use sakshya_types::Timestamp;
use sakshya_types::{CaseId, ObjectId};

#[derive(Debug, Deserialize)]
pub struct AddNoteRequest {
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddMilestoneRequest {
    pub title: String,
    pub outcome: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct AddCommunicationRequest {
    pub channel: String,
    pub participants: Vec<String>,
    pub summary: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct EvidenceMetadataRequest {
    pub canonical_name: String,
    #[serde(default)]
    pub folder_path: Option<String>,
    #[serde(default)]
    pub occurred_at: Option<String>,
    pub collected_by: String,
    pub location: String,
    pub preservation: String,
    pub description: String,
}

#[derive(Debug, Serialize)]
pub struct RecordResponse {
    pub event_id: String,
}

/// POST /v1/cases/:case_id/objects/:object_id/metadata - Record strict evidence metadata.
pub async fn record_evidence_metadata(
    State(state): State<Arc<AppState>>,
    Path((case_id, object_id)): Path<(String, String)>,
    Json(req): Json<EvidenceMetadataRequest>,
) -> Result<Json<RecordResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;
    let object_id = ObjectId::parse(&object_id)
        .map_err(|_| ApiError::bad_request("Invalid object ID format"))?;

    let occurred_at = match req.occurred_at.as_deref() {
        Some(s) if !s.is_empty() => Some(
            Timestamp::parse_rfc3339(s)
                .map_err(|_| ApiError::bad_request("Invalid occurred_at RFC3339"))?,
        ),
        _ => None,
    };

    let mut db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let ctx = state.append_context();

    let mut cmd = RecordEvidenceMetadataCommand::new(
        case_id,
        object_id,
        &req.canonical_name,
        &req.collected_by,
        &req.location,
        &req.preservation,
        &req.description,
    );

    if let Some(fp) = req.folder_path.as_ref().filter(|s| !s.is_empty()) {
        cmd = cmd.with_folder_path(fp.clone());
    }
    if let Some(ts) = occurred_at {
        cmd = cmd.with_occurred_at(ts);
    }

    let tx = db.transaction().map_err(|e| ApiError::internal(e.to_string()))?;
    let event = cmd.execute(&tx, &ctx)?;
    tx.commit().map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(RecordResponse {
        event_id: event.event_id.to_string(),
    }))
}

/// POST /v1/cases/:case_id/notes - Add a note to a case.
pub async fn add_note(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
    Json(req): Json<AddNoteRequest>,
) -> Result<Json<RecordResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let mut db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let ctx = state.append_context();

    let cmd = AddNoteCommand::new(case_id, &req.title, &req.body);

    let tx = db.transaction().map_err(|e| ApiError::internal(e.to_string()))?;
    let event = cmd.execute(&tx, &ctx)?;
    tx.commit().map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(RecordResponse {
        event_id: event.event_id.to_string(),
    }))
}

/// POST /v1/cases/:case_id/milestones - Add a milestone to a case.
pub async fn add_milestone(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
    Json(req): Json<AddMilestoneRequest>,
) -> Result<Json<RecordResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let mut db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let ctx = state.append_context();

    let cmd = RecordMilestoneCommand::new(case_id, &req.title, &req.outcome);

    let tx = db.transaction().map_err(|e| ApiError::internal(e.to_string()))?;
    let event = cmd.execute(&tx, &ctx)?;
    tx.commit().map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(RecordResponse {
        event_id: event.event_id.to_string(),
    }))
}

/// POST /v1/cases/:case_id/communications - Add a communication to a case.
pub async fn add_communication(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
    Json(req): Json<AddCommunicationRequest>,
) -> Result<Json<RecordResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let mut db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let ctx = state.append_context();

    let cmd = RecordCommunicationCommand::new(
        case_id, 
        &req.channel, 
        req.participants.clone(), 
        &req.summary,
        Timestamp::now(),
    );

    let tx = db.transaction().map_err(|e| ApiError::internal(e.to_string()))?;
    let event = cmd.execute(&tx, &ctx)?;
    tx.commit().map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(RecordResponse {
        event_id: event.event_id.to_string(),
    }))
}
