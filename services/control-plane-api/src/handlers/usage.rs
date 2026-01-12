//! Usage and billing handlers.

use axum::{
    extract::{Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_types::{TenantId, UsageMeter, UsageUnit};

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct RecordUsageRequest {
    pub tenant_id: String,
    pub meter: String,
    pub quantity: f64,
    pub tags: Option<Vec<UsageTag>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UsageTag {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Serialize)]
pub struct RecordUsageResponse {
    pub usage_event_id: String,
    pub recorded: bool,
}

#[derive(Debug, Deserialize)]
pub struct GetUsageSummaryQuery {
    pub tenant_id: String,
}

#[derive(Debug, Serialize)]
pub struct UsageSummaryResponse {
    pub tenant_id: String,
    pub total_events: usize,
    pub usage_by_meter: std::collections::HashMap<String, f64>,
}

fn parse_meter(s: &str) -> UsageMeter {
    match s.to_lowercase().as_str() {
        "storage_bytes" => UsageMeter::StorageBytes,
        "egress_bytes" => UsageMeter::EgressBytes,
        "compute_seconds" => UsageMeter::ComputeSeconds,
        "gpu_seconds" => UsageMeter::GpuSeconds,
        "ocr_pages" => UsageMeter::OcrPages,
        "transcription_minutes" => UsageMeter::TranscriptionMinutes,
        "embedding_tokens" => UsageMeter::EmbeddingTokens,
        "llm_input_tokens" => UsageMeter::LlmInputTokens,
        "llm_output_tokens" => UsageMeter::LlmOutputTokens,
        "agent_tool_calls" => UsageMeter::AgentToolCalls,
        "agent_run_minutes" => UsageMeter::AgentRunMinutes,
        "workflow_executions" => UsageMeter::WorkflowExecutions,
        "workflow_steps" => UsageMeter::WorkflowSteps,
        "approval_requests" => UsageMeter::ApprovalRequests,
        "active_seats" => UsageMeter::ActiveSeats,
        "external_shares" => UsageMeter::ExternalShares,
        "external_views" => UsageMeter::ExternalViews,
        "indexed_bytes" => UsageMeter::IndexedBytes,
        "query_count" => UsageMeter::QueryCount,
        _ => UsageMeter::Custom(s.to_string()),
    }
}

fn parse_unit(meter: &UsageMeter) -> UsageUnit {
    match meter {
        UsageMeter::StorageBytes | UsageMeter::EgressBytes | UsageMeter::IndexedBytes => UsageUnit::Bytes,
        UsageMeter::ComputeSeconds | UsageMeter::GpuSeconds => UsageUnit::Seconds,
        UsageMeter::TranscriptionMinutes | UsageMeter::AgentRunMinutes => UsageUnit::Minutes,
        UsageMeter::OcrPages => UsageUnit::Pages,
        UsageMeter::EmbeddingTokens | UsageMeter::LlmInputTokens | UsageMeter::LlmOutputTokens => UsageUnit::Tokens,
        _ => UsageUnit::Count,
    }
}

/// POST /v1/usage-events - Record a usage event
pub async fn record_usage(
    State(state): State<AppState>,
    Json(req): Json<RecordUsageRequest>,
) -> Result<Json<RecordUsageResponse>, ApiError> {
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;

    let meter = parse_meter(&req.meter);
    let unit = parse_unit(&meter);

    let tags: Vec<(String, String)> = req.tags
        .unwrap_or_default()
        .into_iter()
        .map(|t| (t.key, t.value))
        .collect();

    let event_id = if tags.is_empty() {
        state.usage.record(TenantId(tenant_id), meter, req.quantity, unit)
    } else {
        state.usage.record_with_tags(TenantId(tenant_id), meter, req.quantity, unit, tags)
    };

    Ok(Json(RecordUsageResponse {
        usage_event_id: format!("{:?}", event_id),
        recorded: true,
    }))
}

/// GET /v1/usage/summary - Get usage summary for a tenant
pub async fn get_usage_summary(
    State(state): State<AppState>,
    Query(query): Query<GetUsageSummaryQuery>,
) -> Result<Json<UsageSummaryResponse>, ApiError> {
    let tenant_id = query.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;

    let summary = state.usage.get_billing_summary(TenantId(tenant_id));

    Ok(Json(UsageSummaryResponse {
        tenant_id: summary.tenant_id.to_string(),
        total_events: summary.total_events,
        usage_by_meter: summary.usage_by_meter,
    }))
}
