//! Index handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_types::{TenantId, UserId};
use platform_memory::{CreateIndexRequest, IndexId, IngestRequest, IngestSource, SourceType};
use sakshya_types::CaseId;

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateIndexApiRequest {
    pub tenant_id: String,
    pub actor_id: String,
    pub case_id: String,
    pub name: String,
    pub source_export_seal: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct IndexResponse {
    pub id: String,
    pub case_id: String,
    pub name: String,
    pub status: String,
    pub chunk_count: usize,
    pub total_tokens: usize,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct IngestApiRequest {
    pub tenant_id: String,
    pub actor_id: String,
    pub sources: Vec<SourceRequest>,
}

#[derive(Debug, Deserialize)]
pub struct SourceRequest {
    pub source_type: String,
    pub source_ref: String,
    pub content: String,
}

fn parse_source_type(s: &str) -> SourceType {
    match s.to_lowercase().as_str() {
        "event" => SourceType::Event,
        "object" => SourceType::Object,
        "artifact" => SourceType::Artifact,
        "note" => SourceType::Note,
        "communication" => SourceType::Communication,
        _ => SourceType::Note,
    }
}

/// POST /v1/indexes - Create a new index
pub async fn create_index(
    State(state): State<AppState>,
    Json(req): Json<CreateIndexApiRequest>,
) -> Result<Json<IndexResponse>, ApiError> {
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let actor_id = req.actor_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid actor ID"))?;
    let case_id = req.case_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid case ID"))?;

    let index_id = state.memory.create_index(
        TenantId::from_ulid(tenant_id),
        UserId::from_ulid(actor_id),
        CreateIndexRequest {
            case_id: CaseId::from_ulid(case_id),
            name: req.name.clone(),
            source_export_seal: req.source_export_seal,
        },
    );

    Ok(Json(IndexResponse {
        id: index_id.to_string(),
        case_id: req.case_id,
        name: req.name,
        status: "creating".to_string(),
        chunk_count: 0,
        total_tokens: 0,
        created_at: chrono::Utc::now().to_rfc3339(),
    }))
}

/// GET /v1/indexes/:index_id - Get index
pub async fn get_index(
    State(state): State<AppState>,
    Path(index_id): Path<String>,
) -> Result<Json<IndexResponse>, ApiError> {
    let index_id_parsed = index_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid index ID"))?;

    let index = state.memory.get_index(IndexId(index_id_parsed))
        .ok_or_else(|| ApiError::not_found("Index not found"))?;

    Ok(Json(IndexResponse {
        id: index.id.to_string(),
        case_id: index.case_id.to_string(),
        name: index.name,
        status: format!("{:?}", index.status).to_lowercase(),
        chunk_count: index.chunk_count,
        total_tokens: index.total_tokens,
        created_at: index.created_at.to_rfc3339(),
    }))
}

/// POST /v1/indexes/:index_id/ingest - Ingest content
pub async fn ingest(
    State(state): State<AppState>,
    Path(index_id): Path<String>,
    Json(req): Json<IngestApiRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let index_id_parsed = index_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid index ID"))?;
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let actor_id = req.actor_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid actor ID"))?;

    let sources: Vec<IngestSource> = req.sources
        .into_iter()
        .map(|s| IngestSource {
            source_type: parse_source_type(&s.source_type),
            source_ref: s.source_ref,
            content: s.content,
            metadata: None,
        })
        .collect();

    let count = state.memory.ingest(
        TenantId::from_ulid(tenant_id),
        UserId::from_ulid(actor_id),
        IngestRequest {
            index_id: IndexId(index_id_parsed),
            sources,
        },
    )?;

    Ok(Json(serde_json::json!({
        "ingested": true,
        "chunks_created": count
    })))
}
