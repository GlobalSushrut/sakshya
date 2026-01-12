//! Export handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::error::ApiError;
use crate::state::AppState;
use sakshya_kernel::commands::RecordExportCommand;
use sakshya_kernel::ExportProfile;
use sakshya_types::{id::ExportId, CaseId, VersionId};

#[derive(Debug, Serialize)]
pub struct ExportResponse {
    pub export_id: String,
    pub case_id: String,
    pub version_id: Option<String>,
    pub profile: String,
    pub output_path: String,
    pub manifest_hash: String,
    pub generated_at: String,
    pub generated_by: String,
}

#[derive(Debug, Serialize)]
pub struct ExportListResponse {
    pub exports: Vec<ExportResponse>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct GenerateExportRequest {
    pub profile: String,
    #[serde(default)]
    pub version_id: Option<String>,
    #[serde(default)]
    pub output_dir: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct GenerateExportResponse {
    pub export_id: String,
    pub manifest_hash: String,
    pub output_path: String,
}

/// GET /v1/cases/:case_id/exports - List all exports for a case.
pub async fn list_exports(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
) -> Result<Json<ExportListResponse>, ApiError> {
    let case_id_parsed = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;

    let mut stmt = db
        .conn()
        .prepare(
            "SELECT export_id, case_id, version_id, export_profile, seal_hash, export_path, recorded_at, actor_id
             FROM exports WHERE case_id = ? ORDER BY recorded_at DESC",
        )
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let rows = stmt.query_map([case_id_parsed.to_string()], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, Vec<u8>>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, String>(7)?,
        ))
    }).map_err(|e| ApiError::internal(e.to_string()))?;

    let mut exports = Vec::new();
    for row in rows {
        let (export_id, case_id, version_id, profile, seal_hash, output_path, generated_at, generated_by) =
            row.map_err(|e| ApiError::internal(e.to_string()))?;
        exports.push(ExportResponse {
            export_id,
            case_id,
            version_id: Some(version_id),
            profile,
            output_path,
            manifest_hash: hex::encode(&seal_hash),
            generated_at,
            generated_by,
        });
    }

    Ok(Json(ExportListResponse {
        total: exports.len(),
        exports,
    }))
}

/// GET /v1/cases/:case_id/exports/:export_id - Get a single export for a case.
pub async fn get_export(
    State(state): State<Arc<AppState>>,
    Path((case_id, export_id)): Path<(String, String)>,
) -> Result<Json<ExportResponse>, ApiError> {
    let case_id_parsed = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;
    let export_id_parsed = ExportId::parse(&export_id)
        .map_err(|_| ApiError::bad_request("Invalid export ID format"))?;

    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;

    let row: (
        String,
        String,
        String,
        String,
        Vec<u8>,
        String,
        String,
        String,
    ) = db
        .conn()
        .query_row(
            "SELECT export_id, case_id, version_id, export_profile, seal_hash, export_path, recorded_at, actor_id
             FROM exports WHERE case_id = ? AND export_id = ? LIMIT 1",
            [case_id_parsed.to_string(), export_id_parsed.to_string()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, Vec<u8>>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                ))
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => ApiError::not_found("Export not found"),
            _ => ApiError::internal(e.to_string()),
        })?;

    let (
        export_id,
        case_id,
        version_id,
        profile,
        seal_hash,
        output_path,
        generated_at,
        generated_by,
    ) = row;

    Ok(Json(ExportResponse {
        export_id,
        case_id,
        version_id: Some(version_id),
        profile,
        output_path,
        manifest_hash: hex::encode(&seal_hash),
        generated_at,
        generated_by,
    }))
}

/// POST /v1/cases/:case_id/exports - Generate a new export pack.
pub async fn generate_export(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
    Json(req): Json<GenerateExportRequest>,
) -> Result<Json<GenerateExportResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let output_dir = req.output_dir.unwrap_or_else(|| {
        std::env::var("SAKSHYA_EXPORTS_PATH").unwrap_or_else(|_| "./exports".to_string())
    });
    
    let mut db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let ctx = state.append_context();

    let version_id = match req.version_id.as_ref() {
        Some(v) => {
            let parsed = VersionId::parse(v)
                .map_err(|_| ApiError::bad_request("Invalid version ID format"))?;

            let exists: bool = db
                .conn()
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM case_versions WHERE case_id = ? AND version_id = ?)",
                    [case_id.to_string(), parsed.to_string()],
                    |row| row.get(0),
                )
                .map_err(|e| ApiError::internal(e.to_string()))?;

            if !exists {
                return Err(ApiError::not_found("Version not found"));
            }

            parsed
        }
        None => {
            let latest: Option<String> = db
                .conn()
                .query_row(
                    "SELECT version_id FROM case_versions WHERE case_id = ? ORDER BY recorded_at DESC LIMIT 1",
                    [case_id.to_string()],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|e| ApiError::internal(e.to_string()))?;

            let latest = latest.ok_or_else(|| {
                ApiError::bad_request("No versions exist for this case. Create a version before generating an export.")
            })?;

            VersionId::parse(&latest)
                .map_err(|_| ApiError::internal("Invalid version_id stored in database"))?
        }
    };

    let profile = match req.profile.to_lowercase().as_str() {
        "full" => ExportProfile::Full,
        "events_only" | "eventsonly" | "timeline" => ExportProfile::EventsOnly,
        "minimal" | "summary" => ExportProfile::Minimal,
        "evidence_only" => ExportProfile::Full,
        other => {
            return Err(ApiError::bad_request(format!(
                "Invalid profile: {}",
                other
            )))
        }
    };

    let cmd = RecordExportCommand::new(case_id, version_id, profile);

    let tx = db.transaction().map_err(|e| ApiError::internal(e.to_string()))?;
    let (export_id, _event, export_result) =
        cmd.execute(&tx, &ctx, &state.object_store, std::path::Path::new(&output_dir))?;
    tx.commit().map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(GenerateExportResponse {
        export_id: export_id.to_string(),
        manifest_hash: hex::encode(export_result.seal_hash.as_bytes()),
        output_path: export_result.output_path.to_string_lossy().to_string(),
    }))
}

trait OptionalExt<T> {
    fn optional(self) -> Result<Option<T>, rusqlite::Error>;
}

impl<T> OptionalExt<T> for Result<T, rusqlite::Error> {
    fn optional(self) -> Result<Option<T>, rusqlite::Error> {
        match self {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }
}
