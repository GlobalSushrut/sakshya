//! Version handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::error::ApiError;
use crate::state::AppState;
use sakshya_kernel::commands::CreateVersionCommand;
use sakshya_types::{CaseId, VersionId};

#[derive(Debug, Serialize)]
pub struct VersionResponse {
    pub version_id: String,
    pub case_id: String,
    pub label: String,
    pub description: String,
    pub snapshot_hash: String,
    pub event_count: u64,
    pub object_count: u64,
    pub finalized_at: String,
    pub finalized_by: String,
}

#[derive(Debug, Serialize)]
pub struct VersionListResponse {
    pub versions: Vec<VersionResponse>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateVersionRequest {
    #[serde(alias = "purpose")]
    pub label: String,
    #[serde(alias = "message")]
    pub description: String,
}

#[derive(Debug, Serialize)]
pub struct CreateVersionResponse {
    pub version_id: String,
    pub event_id: String,
    pub snapshot_hash: String,
}

/// GET /v1/cases/:case_id/versions - List all versions for a case.
pub async fn list_versions(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
) -> Result<Json<VersionListResponse>, ApiError> {
    let case_id_parsed = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;

    let mut stmt = db.conn().prepare(
        "SELECT
            v.version_id,
            v.case_id,
            v.purpose,
            v.message,
            v.snapshot_hash,
            v.recorded_at,
            v.author_actor_id,
            (SELECT COUNT(*) FROM case_event_log e WHERE e.case_id = v.case_id AND e.recorded_at <= v.recorded_at) AS event_count,
            (SELECT COUNT(*) FROM objects o WHERE o.case_id = v.case_id AND o.recorded_at <= v.recorded_at) AS object_count
         FROM case_versions v
         WHERE v.case_id = ?
         ORDER BY v.recorded_at DESC"
    ).map_err(|e| ApiError::internal(e.to_string()))?;

    let rows = stmt.query_map([case_id_parsed.to_string()], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, Vec<u8>>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, i64>(7)?,
            row.get::<_, i64>(8)?,
        ))
    }).map_err(|e| ApiError::internal(e.to_string()))?;

    let mut versions = Vec::new();
    for row in rows {
        let (version_id, case_id, purpose, message, snapshot_hash, recorded_at, author_actor_id, event_count, object_count) = 
            row.map_err(|e| ApiError::internal(e.to_string()))?;
        versions.push(VersionResponse {
            version_id,
            case_id,
            label: purpose,
            description: message,
            snapshot_hash: hex::encode(&snapshot_hash),
            event_count: event_count.max(0) as u64,
            object_count: object_count.max(0) as u64,
            finalized_at: recorded_at,
            finalized_by: author_actor_id,
        });
    }

    Ok(Json(VersionListResponse {
        total: versions.len(),
        versions,
    }))
}

/// POST /v1/cases/:case_id/versions - Create a new version checkpoint.
pub async fn create_version(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
    Json(req): Json<CreateVersionRequest>,
) -> Result<Json<CreateVersionResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let mut db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let ctx = state.append_context();

    let cmd = CreateVersionCommand::new(case_id, &req.label, &req.description);

    let tx = db.transaction().map_err(|e| ApiError::internal(e.to_string()))?;
    let (version_id, event, snapshot_hash) = cmd.execute(&tx, &ctx)?;
    tx.commit().map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(CreateVersionResponse {
        version_id: version_id.to_string(),
        event_id: event.event_id.to_string(),
        snapshot_hash: hex::encode(snapshot_hash.as_bytes()),
    }))
}

pub async fn get_version(
    State(state): State<Arc<AppState>>,
    Path((case_id, version_id)): Path<(String, String)>,
) -> Result<Json<VersionResponse>, ApiError> {
    let case_id_parsed = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;
    let version_id_parsed = VersionId::parse(&version_id)
        .map_err(|_| ApiError::bad_request("Invalid version ID format"))?;

    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;

    let row: (
        String,
        String,
        String,
        String,
        Vec<u8>,
        String,
        String,
        i64,
        i64,
    ) = db
        .conn()
        .query_row(
            "SELECT
                v.version_id,
                v.case_id,
                v.purpose,
                v.message,
                v.snapshot_hash,
                v.recorded_at,
                v.author_actor_id,
                (SELECT COUNT(*) FROM case_event_log e WHERE e.case_id = v.case_id AND e.recorded_at <= v.recorded_at) AS event_count,
                (SELECT COUNT(*) FROM objects o WHERE o.case_id = v.case_id AND o.recorded_at <= v.recorded_at) AS object_count
             FROM case_versions v
             WHERE v.case_id = ? AND v.version_id = ?
             LIMIT 1",
            [case_id_parsed.to_string(), version_id_parsed.to_string()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Vec<u8>>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, i64>(7)?,
                    row.get::<_, i64>(8)?,
                ))
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => ApiError::not_found("Version not found"),
            _ => ApiError::internal(e.to_string()),
        })?;

    let (
        version_id,
        case_id,
        purpose,
        message,
        snapshot_hash,
        recorded_at,
        author_actor_id,
        event_count,
        object_count,
    ) = row;

    Ok(Json(VersionResponse {
        version_id,
        case_id,
        label: purpose,
        description: message,
        snapshot_hash: hex::encode(&snapshot_hash),
        event_count: event_count.max(0) as u64,
        object_count: object_count.max(0) as u64,
        finalized_at: recorded_at,
        finalized_by: author_actor_id,
    }))
}
