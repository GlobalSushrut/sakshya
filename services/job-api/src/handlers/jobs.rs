//! Job handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_types::{TenantId, UserId};
use platform_workers::{JobId, JobOperation, JobPriority, JobInput, JobInputType, ArtifactId};
use sakshya_types::CaseId;

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct SubmitJobRequest {
    pub tenant_id: String,
    pub actor_id: String,
    pub case_id: String,
    pub operation: String,
    pub inputs: Vec<JobInputRequest>,
    pub priority: Option<String>,
    pub idempotency_key: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct JobInputRequest {
    pub input_type: String,
    pub reference: String,
}

#[derive(Debug, Serialize)]
pub struct JobResponse {
    pub job_id: String,
    pub status: String,
    pub operation: String,
    pub created_at: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SubmitJobResponse {
    pub job_id: String,
    pub status: String,
    pub already_exists: bool,
}

#[derive(Debug, Serialize)]
pub struct ProvenanceResponse {
    pub artifact_id: String,
    pub job_id: String,
    pub operation: String,
    pub sources: Vec<SourceRef>,
    pub tool_name: String,
    pub tool_version: String,
    pub content_hash: String,
    pub created_at: String,
}

#[derive(Debug, Serialize)]
pub struct SourceRef {
    pub source_type: String,
    pub reference: String,
}

fn parse_operation(s: &str) -> JobOperation {
    match s.to_lowercase().as_str() {
        "ocr_pdf" => JobOperation::OcrPdf,
        "ocr_image" => JobOperation::OcrImage,
        "transcribe_audio" => JobOperation::TranscribeAudio,
        "transcribe_video" => JobOperation::TranscribeVideo,
        "parse_document" => JobOperation::ParseDocument,
        "parse_email" => JobOperation::ParseEmail,
        "embed_text" => JobOperation::EmbedText,
        "embed_document" => JobOperation::EmbedDocument,
        "redact_image" => JobOperation::RedactImage,
        "redact_video" => JobOperation::RedactVideo,
        "redact_audio" => JobOperation::RedactAudio,
        "redact_document" => JobOperation::RedactDocument,
        "verify_hash" => JobOperation::VerifyHash,
        "verify_export" => JobOperation::VerifyExport,
        "scan_malware" => JobOperation::ScanMalware,
        _ => JobOperation::Custom(s.to_string()),
    }
}

fn parse_priority(s: Option<&str>) -> JobPriority {
    match s {
        Some("low") => JobPriority::Low,
        Some("high") => JobPriority::High,
        Some("critical") => JobPriority::Critical,
        _ => JobPriority::Normal,
    }
}

fn parse_input_type(s: &str) -> JobInputType {
    match s.to_lowercase().as_str() {
        "object_hash" => JobInputType::ObjectHash,
        "artifact_id" => JobInputType::ArtifactId,
        "export_seal" => JobInputType::ExportSeal,
        "raw_data" => JobInputType::RawData,
        _ => JobInputType::ObjectHash,
    }
}

/// POST /v1/jobs - Submit a new job
pub async fn submit_job(
    State(state): State<AppState>,
    Json(req): Json<SubmitJobRequest>,
) -> Result<Json<SubmitJobResponse>, ApiError> {
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let actor_id = req.actor_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid actor ID"))?;
    let case_id = req.case_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid case ID"))?;

    let operation = parse_operation(&req.operation);
    let priority = parse_priority(req.priority.as_deref());

    let inputs: Vec<JobInput> = req.inputs
        .into_iter()
        .map(|i| JobInput {
            input_type: parse_input_type(&i.input_type),
            reference: i.reference,
            metadata: None,
        })
        .collect();

    let result = state.jobs.submit_job(
        TenantId::from_ulid(tenant_id),
        UserId::from_ulid(actor_id),
        CaseId::from_ulid(case_id),
        operation,
        inputs,
        priority,
        req.idempotency_key,
    );

    Ok(Json(SubmitJobResponse {
        job_id: result.job_id().to_string(),
        status: "pending".to_string(),
        already_exists: !result.is_new(),
    }))
}

/// GET /v1/jobs/:job_id - Get job status
pub async fn get_job(
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Json<JobResponse>, ApiError> {
    let job_id_parsed = job_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid job ID"))?;

    let job = state.jobs.get_job(JobId(job_id_parsed))
        .ok_or_else(|| ApiError::not_found("Job not found"))?;

    Ok(Json(JobResponse {
        job_id: job.id.to_string(),
        status: format!("{:?}", job.status).to_lowercase(),
        operation: format!("{:?}", job.operation),
        created_at: job.created_at.to_rfc3339(),
        started_at: job.started_at.map(|t| t.to_rfc3339()),
        completed_at: job.completed_at.map(|t| t.to_rfc3339()),
        error: job.error,
    }))
}

/// POST /v1/jobs/:job_id/cancel - Cancel a job
pub async fn cancel_job(
    State(state): State<AppState>,
    Path(job_id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let job_id_parsed = job_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid job ID"))?;

    // In production, get actor_id from auth context
    let actor_id = UserId::new();

    state.jobs.cancel_job(JobId(job_id_parsed), actor_id)?;

    Ok(Json(serde_json::json!({
        "cancelled": true,
        "job_id": job_id
    })))
}

/// GET /v1/cases/:case_id/jobs - List jobs for a case
pub async fn list_jobs(
    State(state): State<AppState>,
    Path(case_id): Path<String>,
) -> Result<Json<Vec<JobResponse>>, ApiError> {
    let case_id_parsed = case_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid case ID"))?;

    // In production, get tenant_id from auth context
    let tenant_id = TenantId::new();

    let jobs = state.jobs.list_jobs(tenant_id, CaseId::from_ulid(case_id_parsed));

    let responses: Vec<JobResponse> = jobs
        .into_iter()
        .map(|j| JobResponse {
            job_id: j.id.to_string(),
            status: format!("{:?}", j.status).to_lowercase(),
            operation: format!("{:?}", j.operation),
            created_at: j.created_at.to_rfc3339(),
            started_at: j.started_at.map(|t| t.to_rfc3339()),
            completed_at: j.completed_at.map(|t| t.to_rfc3339()),
            error: j.error,
        })
        .collect();

    Ok(Json(responses))
}

/// GET /v1/artifacts/:artifact_id - Get artifact metadata
pub async fn get_artifact(
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let artifact_id_parsed = artifact_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid artifact ID"))?;

    let provenance = state.jobs.get_provenance(ArtifactId(artifact_id_parsed))
        .ok_or_else(|| ApiError::not_found("Artifact not found"))?;

    Ok(Json(serde_json::json!({
        "artifact_id": provenance.artifact_id.to_string(),
        "content_hash": provenance.content_hash,
        "size_bytes": provenance.size_bytes,
        "created_at": provenance.created_at.to_rfc3339(),
    })))
}

/// GET /v1/artifacts/:artifact_id/provenance - Get artifact provenance
pub async fn get_provenance(
    State(state): State<AppState>,
    Path(artifact_id): Path<String>,
) -> Result<Json<ProvenanceResponse>, ApiError> {
    let artifact_id_parsed = artifact_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid artifact ID"))?;

    let provenance = state.jobs.get_provenance(ArtifactId(artifact_id_parsed))
        .ok_or_else(|| ApiError::not_found("Artifact not found"))?;

    let sources: Vec<SourceRef> = provenance.sources
        .iter()
        .map(|s| SourceRef {
            source_type: format!("{:?}", s.source_type).to_lowercase(),
            reference: s.reference.clone(),
        })
        .collect();

    Ok(Json(ProvenanceResponse {
        artifact_id: provenance.artifact_id.to_string(),
        job_id: provenance.job_id.to_string(),
        operation: format!("{:?}", provenance.operation),
        sources,
        tool_name: provenance.tool.name,
        tool_version: provenance.tool.version,
        content_hash: provenance.content_hash,
        created_at: provenance.created_at.to_rfc3339(),
    }))
}
