//! Agent handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_types::{TenantId, UserId};
use platform_agents::{
    AgentRunId, AgentType, FeedbackType, ProvideFeedbackRequest, StartAgentRequest, TokenBudget,
};
use sakshya_types::CaseId;

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct StartRunApiRequest {
    pub tenant_id: String,
    pub actor_id: String,
    pub case_id: String,
    pub agent_type: String,
    pub model_id: String,
    pub system_prompt: Option<String>,
    pub user_prompt: String,
    pub workflow_run_id: Option<String>,
    pub max_tokens: Option<u64>,
    pub allowed_tools: Option<Vec<String>>,
    pub denied_tools: Option<Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct AgentRunResponse {
    pub id: String,
    pub case_id: String,
    pub agent_type: String,
    pub status: String,
    pub model_id: String,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub token_usage: TokenUsageResponse,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TokenUsageResponse {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub total_tokens: u64,
}

#[derive(Debug, Deserialize)]
pub struct ProvideFeedbackApiRequest {
    pub actor_id: String,
    pub feedback_type: String,
    pub rating: Option<i32>,
    pub comment: Option<String>,
}

fn parse_agent_type(s: &str) -> AgentType {
    match s.to_lowercase().as_str() {
        "summarizer" => AgentType::Summarizer,
        "qa" => AgentType::QA,
        "extractor" => AgentType::Extractor,
        "timeline_analyzer" => AgentType::TimelineAnalyzer,
        "document_reviewer" => AgentType::DocumentReviewer,
        _ => AgentType::Custom(s.to_string()),
    }
}

fn parse_feedback_type(s: &str) -> FeedbackType {
    match s.to_lowercase().as_str() {
        "quality" => FeedbackType::Quality,
        "citation_accuracy" => FeedbackType::CitationAccuracy,
        "correctness" => FeedbackType::Correctness,
        "helpfulness" => FeedbackType::Helpfulness,
        "safety_concern" => FeedbackType::SafetyConcern,
        _ => FeedbackType::Quality,
    }
}

/// POST /v1/agent-runs - Start a new agent run
pub async fn start_run(
    State(state): State<AppState>,
    Json(req): Json<StartRunApiRequest>,
) -> Result<Json<AgentRunResponse>, ApiError> {
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let actor_id = req.actor_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid actor ID"))?;
    let case_id = req.case_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid case ID"))?;

    let workflow_run_id = req.workflow_run_id
        .map(|id| id.parse::<ulid::Ulid>())
        .transpose()
        .map_err(|_| ApiError::bad_request("Invalid workflow run ID"))?
        .map(platform_workflows::WorkflowRunId);

    let budget = req.max_tokens.map(|max| TokenBudget {
        max_total_tokens: max,
        ..Default::default()
    });

    let run_id = state.agents.start_run(
        TenantId::from_ulid(tenant_id),
        UserId::from_ulid(actor_id),
        StartAgentRequest {
            case_id: CaseId::from_ulid(case_id),
            agent_type: parse_agent_type(&req.agent_type),
            model_id: req.model_id.clone(),
            system_prompt: req.system_prompt,
            user_prompt: req.user_prompt,
            workflow_run_id,
            budget,
            allowed_tools: req.allowed_tools,
            denied_tools: req.denied_tools,
        },
    );

    let run = state.agents.get_run(run_id)
        .ok_or_else(|| ApiError::not_found("Run not found"))?;

    Ok(Json(AgentRunResponse {
        id: run.id.to_string(),
        case_id: run.case_id.to_string(),
        agent_type: format!("{:?}", run.agent_type),
        status: format!("{:?}", run.status).to_lowercase(),
        model_id: run.model_id,
        started_at: run.started_at.to_rfc3339(),
        completed_at: run.completed_at.map(|t| t.to_rfc3339()),
        token_usage: TokenUsageResponse {
            input_tokens: run.token_usage.input_tokens,
            output_tokens: run.token_usage.output_tokens,
            total_tokens: run.token_usage.total_tokens,
        },
        error: run.error,
    }))
}

/// GET /v1/agent-runs/:run_id - Get agent run
pub async fn get_run(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
) -> Result<Json<AgentRunResponse>, ApiError> {
    let run_id_parsed = run_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid run ID"))?;

    let run = state.agents.get_run(AgentRunId(run_id_parsed))
        .ok_or_else(|| ApiError::not_found("Run not found"))?;

    Ok(Json(AgentRunResponse {
        id: run.id.to_string(),
        case_id: run.case_id.to_string(),
        agent_type: format!("{:?}", run.agent_type),
        status: format!("{:?}", run.status).to_lowercase(),
        model_id: run.model_id,
        started_at: run.started_at.to_rfc3339(),
        completed_at: run.completed_at.map(|t| t.to_rfc3339()),
        token_usage: TokenUsageResponse {
            input_tokens: run.token_usage.input_tokens,
            output_tokens: run.token_usage.output_tokens,
            total_tokens: run.token_usage.total_tokens,
        },
        error: run.error,
    }))
}

/// POST /v1/agent-runs/:run_id/feedback - Provide feedback
pub async fn provide_feedback(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(req): Json<ProvideFeedbackApiRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let run_id_parsed = run_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid run ID"))?;
    let actor_id = req.actor_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid actor ID"))?;

    let feedback_id = state.agents.provide_feedback(
        UserId::from_ulid(actor_id),
        ProvideFeedbackRequest {
            run_id: AgentRunId(run_id_parsed),
            feedback_type: parse_feedback_type(&req.feedback_type),
            rating: req.rating,
            comment: req.comment,
        },
    )?;

    Ok(Json(serde_json::json!({
        "submitted": true,
        "feedback_id": feedback_id.to_string()
    })))
}

/// GET /v1/cases/:case_id/agent-runs - List agent runs for a case
pub async fn list_runs(
    State(state): State<AppState>,
    Path(case_id): Path<String>,
) -> Result<Json<Vec<AgentRunResponse>>, ApiError> {
    let case_id_parsed = case_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid case ID"))?;

    // In production, get tenant_id from auth context
    let tenant_id = TenantId::new();

    let runs = state.agents.list_runs(tenant_id, CaseId::from_ulid(case_id_parsed));

    let responses: Vec<AgentRunResponse> = runs
        .into_iter()
        .map(|r| AgentRunResponse {
            id: r.id.to_string(),
            case_id: r.case_id.to_string(),
            agent_type: format!("{:?}", r.agent_type),
            status: format!("{:?}", r.status).to_lowercase(),
            model_id: r.model_id,
            started_at: r.started_at.to_rfc3339(),
            completed_at: r.completed_at.map(|t| t.to_rfc3339()),
            token_usage: TokenUsageResponse {
                input_tokens: r.token_usage.input_tokens,
                output_tokens: r.token_usage.output_tokens,
                total_tokens: r.token_usage.total_tokens,
            },
            error: r.error,
        })
        .collect();

    Ok(Json(responses))
}
