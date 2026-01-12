//! Query handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_types::{TenantId, UserId};
use platform_memory::{ChunkId, IndexId, QueryRequest, QueryType};

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct QueryApiRequest {
    pub tenant_id: String,
    pub actor_id: String,
    pub index_id: String,
    pub query: String,
    pub query_type: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct QueryResponse {
    pub query_id: String,
    pub results: Vec<QueryResultResponse>,
    pub total_count: usize,
    pub query_time_ms: u64,
}

#[derive(Debug, Serialize)]
pub struct QueryResultResponse {
    pub chunk_id: String,
    pub content: String,
    pub score: f32,
    pub source_type: String,
    pub source_ref: String,
    pub highlights: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct CitedResponse {
    pub statements: Vec<CitedStatement>,
    pub citations: Vec<CitationResponse>,
}

#[derive(Debug, Serialize)]
pub struct CitedStatement {
    pub text: String,
    pub citation_ids: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct CitationResponse {
    pub id: String,
    pub source_type: String,
    pub source_ref: String,
    pub excerpt: Option<String>,
}

fn parse_query_type(s: Option<&str>) -> QueryType {
    match s {
        Some("semantic") => QueryType::Semantic,
        Some("keyword") => QueryType::Keyword,
        Some("entity_graph") => QueryType::EntityGraph,
        _ => QueryType::Hybrid,
    }
}

/// POST /v1/query - Query the memory
pub async fn query(
    State(state): State<AppState>,
    Json(req): Json<QueryApiRequest>,
) -> Result<Json<QueryResponse>, ApiError> {
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let actor_id = req.actor_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid actor ID"))?;
    let index_id = req.index_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid index ID"))?;

    let response = state.memory.query(
        TenantId::from_ulid(tenant_id),
        UserId::from_ulid(actor_id),
        QueryRequest {
            index_id: IndexId(index_id),
            query: req.query,
            query_type: parse_query_type(req.query_type.as_deref()),
            limit: req.limit,
            filters: None,
            include_citations: true,
        },
    )?;

    let results: Vec<QueryResultResponse> = response.results
        .into_iter()
        .map(|r| QueryResultResponse {
            chunk_id: r.chunk_id.to_string(),
            content: r.content,
            score: r.score,
            source_type: format!("{:?}", r.citation.source_type).to_lowercase(),
            source_ref: r.citation.source_ref,
            highlights: r.highlights,
        })
        .collect();

    Ok(Json(QueryResponse {
        query_id: response.query_id.to_string(),
        results,
        total_count: response.total_count,
        query_time_ms: response.query_time_ms,
    }))
}

/// POST /v1/query/cited - Query with full citations
pub async fn query_with_citations(
    State(state): State<AppState>,
    Json(req): Json<QueryApiRequest>,
) -> Result<Json<CitedResponse>, ApiError> {
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let actor_id = req.actor_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid actor ID"))?;
    let index_id = req.index_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid index ID"))?;

    let response = state.memory.query_with_citations(
        TenantId::from_ulid(tenant_id),
        UserId::from_ulid(actor_id),
        QueryRequest {
            index_id: IndexId(index_id),
            query: req.query,
            query_type: parse_query_type(req.query_type.as_deref()),
            limit: req.limit,
            filters: None,
            include_citations: true,
        },
    )?;

    let statements: Vec<CitedStatement> = response.statements
        .into_iter()
        .map(|s| CitedStatement {
            text: s.text,
            citation_ids: s.citations.iter().map(|c| c.id.to_string()).collect(),
        })
        .collect();

    let citations: Vec<CitationResponse> = response.all_citations
        .into_iter()
        .map(|c| CitationResponse {
            id: c.id.to_string(),
            source_type: format!("{:?}", c.source_type).to_lowercase(),
            source_ref: c.source_ref,
            excerpt: c.excerpt,
        })
        .collect();

    Ok(Json(CitedResponse { statements, citations }))
}

/// GET /v1/citations/:chunk_id - Get citation for a chunk
pub async fn get_citation(
    State(state): State<AppState>,
    Path(chunk_id): Path<String>,
) -> Result<Json<CitationResponse>, ApiError> {
    let chunk_id_parsed = chunk_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid chunk ID"))?;

    let citation = state.memory.get_citation(ChunkId(chunk_id_parsed))
        .ok_or_else(|| ApiError::not_found("Citation not found"))?;

    Ok(Json(CitationResponse {
        id: chunk_id,
        source_type: format!("{:?}", citation.source_type).to_lowercase(),
        source_ref: citation.source_ref,
        excerpt: None,
    }))
}
