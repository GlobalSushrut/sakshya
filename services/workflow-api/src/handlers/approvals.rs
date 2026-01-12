//! Approval handlers for HITL gates.

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_types::{TenantId, UserId};
use platform_workflows::{ApprovalDecision, ApprovalId, SubmitApprovalRequest};

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct ListPendingQuery {
    pub tenant_id: String,
    pub user_id: String,
}

#[derive(Debug, Serialize)]
pub struct ApprovalResponse {
    pub id: String,
    pub run_id: String,
    pub case_id: String,
    pub title: String,
    pub status: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct SubmitDecisionRequest {
    pub actor_id: String,
    pub decision: String,
    pub reason: Option<String>,
}

fn parse_decision(s: &str) -> ApprovalDecision {
    match s.to_lowercase().as_str() {
        "approve" => ApprovalDecision::Approve,
        "reject" => ApprovalDecision::Reject,
        "needs_more_info" => ApprovalDecision::NeedsMoreInfo,
        _ => ApprovalDecision::Reject,
    }
}

/// GET /v1/approvals - List pending approvals for a user
pub async fn list_pending(
    State(state): State<AppState>,
    Query(query): Query<ListPendingQuery>,
) -> Result<Json<Vec<ApprovalResponse>>, ApiError> {
    let tenant_id = query.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let user_id = query.user_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid user ID"))?;

    let approvals = state.workflows.list_pending_approvals(
        TenantId::from_ulid(tenant_id),
        UserId::from_ulid(user_id),
    );

    let responses: Vec<ApprovalResponse> = approvals
        .into_iter()
        .map(|a| ApprovalResponse {
            id: a.id.to_string(),
            run_id: a.run_id.to_string(),
            case_id: a.case_id.to_string(),
            title: a.title,
            status: format!("{:?}", a.status).to_lowercase(),
            created_at: a.created_at.to_rfc3339(),
        })
        .collect();

    Ok(Json(responses))
}

/// POST /v1/approvals/:approval_id - Submit approval decision
pub async fn submit_decision(
    State(state): State<AppState>,
    Path(approval_id): Path<String>,
    Json(req): Json<SubmitDecisionRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let approval_id_parsed = approval_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid approval ID"))?;
    let actor_id = req.actor_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid actor ID"))?;

    let decision = parse_decision(&req.decision);

    state.workflows.submit_approval(
        UserId::from_ulid(actor_id),
        SubmitApprovalRequest {
            approval_id: ApprovalId(approval_id_parsed),
            decision,
            reason: req.reason,
        },
    )?;

    Ok(Json(serde_json::json!({
        "submitted": true,
        "approval_id": approval_id,
        "decision": req.decision
    })))
}
