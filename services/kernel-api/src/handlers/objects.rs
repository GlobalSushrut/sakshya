//! Object handlers.

use axum::{
    body::Body,
    extract::{Multipart, Path, State},
    http::header,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::error::ApiError;
use crate::state::AppState;
use sakshya_kernel::commands::AddObjectCommand;
use sakshya_types::{CaseId, ObjectId, Timestamp};

#[derive(Debug, Serialize)]
pub struct ObjectResponse {
    pub object_id: String,
    pub case_id: String,
    pub canonical_name: String,
    pub content_hash: String,
    pub mime_type: String,
    pub byte_size: i64,
    pub folder_path: Option<String>,
    pub occurred_at: Option<String>,
    pub source_event_id: String,
    pub recorded_at: String,
    pub recorded_by: String,
    pub recorded_device: String,
}

#[derive(Debug, Serialize)]
pub struct ObjectListResponse {
    pub objects: Vec<ObjectResponse>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct UploadObjectResponse {
    pub object_id: String,
    pub event_id: String,
    pub content_hash: String,
}

/// GET /v1/cases/:case_id/objects/:object_id - Get a single object for a case.
pub async fn get_object(
    State(state): State<Arc<AppState>>,
    Path((case_id, object_id)): Path<(String, String)>,
) -> Result<Json<ObjectResponse>, ApiError> {
    let case_id_parsed = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;
    let object_id_parsed = ObjectId::parse(&object_id)
        .map_err(|_| ApiError::bad_request("Invalid object ID format"))?;

    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;

    let row: (
        String,
        String,
        String,
        Vec<u8>,
        String,
        i64,
        Option<String>,
        Option<String>,
        String,
        String,
        String,
        String,
    ) = db
        .conn()
        .query_row(
            "SELECT 
                o.object_id,
                o.case_id,
                o.canonical_name,
                o.content_hash,
                o.mime_type,
                o.byte_size,
                o.folder_path,
                o.occurred_at,
                o.source_event_id,
                o.recorded_at,
                e.actor_id,
                e.device_id
            FROM objects o
            JOIN case_event_log e ON e.event_id = o.source_event_id
            WHERE o.case_id = ? AND o.object_id = ?
            LIMIT 1",
            [case_id_parsed.to_string(), object_id_parsed.to_string()],
            |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Vec<u8>>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, i64>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    row.get::<_, Option<String>>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, String>(11)?,
                ))
            },
        )
        .map_err(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => ApiError::not_found("Object not found"),
            _ => ApiError::internal(e.to_string()),
        })?;

    let (
        object_id,
        case_id,
        canonical_name,
        content_hash,
        mime_type,
        byte_size,
        folder_path,
        occurred_at,
        source_event_id,
        recorded_at,
        recorded_by,
        recorded_device,
    ) = row;

    Ok(Json(ObjectResponse {
        object_id,
        case_id,
        canonical_name,
        content_hash: hex::encode(&content_hash),
        mime_type,
        byte_size,
        folder_path,
        occurred_at,
        source_event_id,
        recorded_at,
        recorded_by,
        recorded_device,
    }))
}

/// GET /v1/cases/:case_id/objects - List all objects for a case.
pub async fn list_objects(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
) -> Result<Json<ObjectListResponse>, ApiError> {
    let case_id_parsed = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;

    let mut stmt = db
        .conn()
        .prepare(
            "SELECT 
                o.object_id,
                o.case_id,
                o.canonical_name,
                o.content_hash,
                o.mime_type,
                o.byte_size,
                o.folder_path,
                o.occurred_at,
                o.source_event_id,
                o.recorded_at,
                e.actor_id,
                e.device_id
            FROM objects o
            JOIN case_event_log e ON e.event_id = o.source_event_id
            WHERE o.case_id = ?
            ORDER BY o.recorded_at ASC",
        )
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let rows = stmt
        .query_map([case_id_parsed.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Vec<u8>>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, i64>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, Option<String>>(7)?,
                row.get::<_, String>(8)?,
                row.get::<_, String>(9)?,
                row.get::<_, String>(10)?,
                row.get::<_, String>(11)?,
            ))
        })
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let mut objects = Vec::new();
    for row in rows {
        let (
            object_id,
            case_id,
            canonical_name,
            content_hash,
            mime_type,
            byte_size,
            folder_path,
            occurred_at,
            source_event_id,
            recorded_at,
            recorded_by,
            recorded_device,
        ) = row.map_err(|e| ApiError::internal(e.to_string()))?;
        objects.push(ObjectResponse {
            object_id,
            case_id,
            canonical_name,
            content_hash: hex::encode(&content_hash),
            mime_type,
            byte_size,
            folder_path,
            occurred_at,
            source_event_id,
            recorded_at,
            recorded_by,
            recorded_device,
        });
    }

    Ok(Json(ObjectListResponse {
        total: objects.len(),
        objects,
    }))
}

/// POST /v1/cases/:case_id/objects - Upload a new object (multipart).
pub async fn upload_object(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
    mut multipart: Multipart,
) -> Result<Json<UploadObjectResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let mut canonical_name: Option<String> = None;
    let mut mime_type: Option<String> = None;
    let mut content: Option<Vec<u8>> = None;
    let mut folder_path: Option<String> = None;
    let mut occurred_at: Option<Timestamp> = None;

    while let Some(field) = multipart.next_field().await.map_err(|e| ApiError::bad_request(e.to_string()))? {
        let name = field.name().unwrap_or("").to_string();

        match name.as_str() {
            "file" => {
                canonical_name = field.file_name().map(|s| s.to_string());
                mime_type = field.content_type().map(|s| s.to_string());
                content = Some(field.bytes().await.map_err(|e| ApiError::bad_request(e.to_string()))?.to_vec());
            }
            "mime_type" => {
                let val = field.text().await.map_err(|e| ApiError::bad_request(e.to_string()))?;
                if !val.is_empty() {
                    mime_type = Some(val);
                }
            }
            "name" | "canonical_name" => {
                let val = field.text().await.map_err(|e| ApiError::bad_request(e.to_string()))?;
                if !val.is_empty() {
                    canonical_name = Some(val);
                }
            }
            "folder_path" => {
                let val = field.text().await.map_err(|e| ApiError::bad_request(e.to_string()))?;
                if !val.is_empty() {
                    folder_path = Some(val);
                }
            }
            "occurred_at" => {
                let val = field.text().await.map_err(|e| ApiError::bad_request(e.to_string()))?;
                if !val.is_empty() {
                    occurred_at = Some(
                        Timestamp::parse_rfc3339(&val)
                            .map_err(|_| ApiError::bad_request("Invalid occurred_at RFC3339"))?,
                    );
                }
            }
            _ => {}
        }
    }

    let content = content.ok_or_else(|| ApiError::bad_request("Missing file field"))?;
    let canonical_name = canonical_name.unwrap_or_else(|| "unnamed".to_string());
    let mime_type = mime_type.unwrap_or_else(|| "application/octet-stream".to_string());

    let mut db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let ctx = state.append_context();

    let mut cmd = AddObjectCommand::new(case_id, &canonical_name, &mime_type, content);

    if let Some(folder_path) = folder_path {
        cmd = cmd.with_folder_path(folder_path);
    }

    if let Some(occurred_at) = occurred_at {
        cmd = cmd.with_occurred_at(occurred_at);
    }

    let tx = db.transaction().map_err(|e| ApiError::internal(e.to_string()))?;
    let (object_id, event) = cmd.execute(&tx, &ctx, &state.object_store)?;
    tx.commit().map_err(|e| ApiError::internal(e.to_string()))?;

    // Get content hash from event payload
    let content_hash = if let sakshya_types::event::EventPayload::ObjectAdded { content_hash, .. } = &event.payload {
        hex::encode(content_hash.as_bytes())
    } else {
        String::new()
    };

    Ok(Json(UploadObjectResponse {
        object_id: object_id.to_string(),
        event_id: event.event_id.to_string(),
        content_hash,
    }))
}

/// GET /v1/objects/:object_id/download - Download object content.
pub async fn download_object(
    State(state): State<Arc<AppState>>,
    Path(object_id): Path<String>,
) -> Result<Response, ApiError> {
    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;

    // Get object metadata
    let row: (String, Vec<u8>, String) = db.conn().query_row(
        "SELECT canonical_name, content_hash, mime_type FROM objects WHERE object_id = ?",
        [&object_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    ).map_err(|e| match e {
        rusqlite::Error::QueryReturnedNoRows => ApiError::not_found("Object not found"),
        _ => ApiError::internal(e.to_string()),
    })?;

    let (canonical_name, content_hash_bytes, mime_type) = row;

    // Retrieve content from object store
    let hash_array: [u8; 32] = content_hash_bytes.try_into()
        .map_err(|_| ApiError::internal("Invalid content hash length"))?;
    let content_hash = sakshya_types::Blake3Hash::from_bytes(hash_array);
    let content = state.object_store.retrieve(&content_hash)
        .map_err(|e| ApiError::not_found(format!("Object content not found: {}", e)))?;

    let response = Response::builder()
        .header(header::CONTENT_TYPE, mime_type)
        .header(header::CONTENT_DISPOSITION, format!("attachment; filename=\"{}\"", canonical_name))
        .header(header::CONTENT_LENGTH, content.len())
        .body(Body::from(content))
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(response)
}
