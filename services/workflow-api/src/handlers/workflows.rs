//! Workflow handlers.

use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_types::{TenantId, UserId};
use platform_workflows::{
    CreateWorkflowRequest, NodeType, TriggerWorkflowRequest, WorkflowEdge, WorkflowEvent,
    WorkflowId, WorkflowNode, WorkflowRunId,
};
use sakshya_types::CaseId;

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateWorkflowApiRequest {
    pub tenant_id: String,
    pub actor_id: String,
    pub name: String,
    pub description: Option<String>,
    pub nodes: Vec<NodeRequest>,
    pub edges: Vec<EdgeRequest>,
}

#[derive(Debug, Deserialize)]
pub struct NodeRequest {
    pub id: String,
    pub node_type: String,
    pub name: String,
    pub config: serde_json::Value,
    pub requires_approval: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct EdgeRequest {
    pub from_node: String,
    pub to_node: String,
    pub condition: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct WorkflowResponse {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub node_count: usize,
    pub is_active: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct TriggerRunApiRequest {
    pub tenant_id: String,
    pub actor_id: String,
    pub workflow_id: String,
    pub case_id: String,
    pub initial_context: Option<serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct WorkflowRunResponse {
    pub id: String,
    pub workflow_id: String,
    pub case_id: String,
    pub status: String,
    pub current_node: Option<String>,
    pub started_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct WorkflowStepResponse {
    pub id: String,
    pub node_id: String,
    pub node_type: String,
    pub status: String,
    pub started_at: String,
    pub completed_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SendEventRequest {
    pub event_type: String,
    pub payload: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct ListWorkflowsQuery {
    pub tenant_id: String,
}

fn parse_node_type(s: &str) -> NodeType {
    match s.to_lowercase().as_str() {
        "start" => NodeType::Start,
        "end" => NodeType::End,
        "ingest" => NodeType::Ingest,
        "process" => NodeType::Process,
        "extract" => NodeType::Extract,
        "summarize" => NodeType::Summarize,
        "approval" => NodeType::Approval,
        "export" => NodeType::Export,
        "release" => NodeType::Release,
        "agent" => NodeType::Agent,
        "query" => NodeType::Query,
        "condition" => NodeType::Condition,
        "wait_for_event" => NodeType::WaitForEvent,
        _ => NodeType::Custom(s.to_string()),
    }
}

/// POST /v1/workflows - Create a new workflow
pub async fn create_workflow(
    State(state): State<AppState>,
    Json(req): Json<CreateWorkflowApiRequest>,
) -> Result<Json<WorkflowResponse>, ApiError> {
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let actor_id = req.actor_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid actor ID"))?;

    let nodes: Vec<WorkflowNode> = req.nodes
        .into_iter()
        .map(|n| WorkflowNode {
            id: n.id,
            node_type: parse_node_type(&n.node_type),
            name: n.name,
            config: n.config,
            required_permissions: vec![],
            data_scope: None,
            is_deterministic: true,
            requires_approval: n.requires_approval.unwrap_or(false),
        })
        .collect();

    let edges: Vec<WorkflowEdge> = req.edges
        .into_iter()
        .map(|e| WorkflowEdge {
            from_node: e.from_node,
            to_node: e.to_node,
            condition: e.condition,
        })
        .collect();

    let workflow_id = state.workflows.create_workflow(
        TenantId::from_ulid(tenant_id),
        UserId::from_ulid(actor_id),
        CreateWorkflowRequest {
            name: req.name.clone(),
            description: req.description.clone(),
            nodes: nodes.clone(),
            edges,
        },
    );

    Ok(Json(WorkflowResponse {
        id: workflow_id.to_string(),
        name: req.name,
        description: req.description,
        node_count: nodes.len(),
        is_active: true,
        created_at: chrono::Utc::now().to_rfc3339(),
    }))
}

/// GET /v1/workflows - List workflows
pub async fn list_workflows(
    State(state): State<AppState>,
    Query(query): Query<ListWorkflowsQuery>,
) -> Result<Json<Vec<WorkflowResponse>>, ApiError> {
    let tenant_id = query.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;

    let workflows = state.workflows.list_workflows(TenantId::from_ulid(tenant_id));

    let responses: Vec<WorkflowResponse> = workflows
        .into_iter()
        .map(|w| WorkflowResponse {
            id: w.id.to_string(),
            name: w.name,
            description: w.description,
            node_count: w.nodes.len(),
            is_active: w.is_active,
            created_at: w.created_at.to_rfc3339(),
        })
        .collect();

    Ok(Json(responses))
}

/// GET /v1/workflows/:workflow_id - Get workflow
pub async fn get_workflow(
    State(state): State<AppState>,
    Path(workflow_id): Path<String>,
) -> Result<Json<WorkflowResponse>, ApiError> {
    let workflow_id_parsed = workflow_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid workflow ID"))?;

    let workflow = state.workflows.get_workflow(WorkflowId(workflow_id_parsed))
        .ok_or_else(|| ApiError::not_found("Workflow not found"))?;

    Ok(Json(WorkflowResponse {
        id: workflow.id.to_string(),
        name: workflow.name,
        description: workflow.description,
        node_count: workflow.nodes.len(),
        is_active: workflow.is_active,
        created_at: workflow.created_at.to_rfc3339(),
    }))
}

/// POST /v1/workflow-runs - Trigger a workflow run
pub async fn trigger_run(
    State(state): State<AppState>,
    Json(req): Json<TriggerRunApiRequest>,
) -> Result<Json<WorkflowRunResponse>, ApiError> {
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let actor_id = req.actor_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid actor ID"))?;
    let workflow_id = req.workflow_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid workflow ID"))?;
    let case_id = req.case_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid case ID"))?;

    let run_id = state.workflows.trigger_run(
        TenantId::from_ulid(tenant_id),
        UserId::from_ulid(actor_id),
        TriggerWorkflowRequest {
            workflow_id: WorkflowId(workflow_id),
            case_id: CaseId::from_ulid(case_id),
            initial_context: req.initial_context,
        },
    )?;

    let run = state.workflows.get_run(run_id)
        .ok_or_else(|| ApiError::not_found("Run not found"))?;

    Ok(Json(WorkflowRunResponse {
        id: run.id.to_string(),
        workflow_id: run.workflow_id.to_string(),
        case_id: run.case_id.to_string(),
        status: format!("{:?}", run.status).to_lowercase(),
        current_node: run.current_node,
        started_at: run.started_at.to_rfc3339(),
        completed_at: run.completed_at.map(|t| t.to_rfc3339()),
    }))
}

/// GET /v1/workflow-runs/:run_id - Get workflow run
pub async fn get_run(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
) -> Result<Json<WorkflowRunResponse>, ApiError> {
    let run_id_parsed = run_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid run ID"))?;

    let run = state.workflows.get_run(WorkflowRunId(run_id_parsed))
        .ok_or_else(|| ApiError::not_found("Run not found"))?;

    Ok(Json(WorkflowRunResponse {
        id: run.id.to_string(),
        workflow_id: run.workflow_id.to_string(),
        case_id: run.case_id.to_string(),
        status: format!("{:?}", run.status).to_lowercase(),
        current_node: run.current_node,
        started_at: run.started_at.to_rfc3339(),
        completed_at: run.completed_at.map(|t| t.to_rfc3339()),
    }))
}

/// GET /v1/workflow-runs/:run_id/steps - Get workflow run steps
pub async fn get_run_steps(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
) -> Result<Json<Vec<WorkflowStepResponse>>, ApiError> {
    let run_id_parsed = run_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid run ID"))?;

    let steps = state.workflows.get_run_steps(WorkflowRunId(run_id_parsed));

    let responses: Vec<WorkflowStepResponse> = steps
        .into_iter()
        .map(|s| WorkflowStepResponse {
            id: s.id.to_string(),
            node_id: s.node_id,
            node_type: format!("{:?}", s.node_type),
            status: format!("{:?}", s.status).to_lowercase(),
            started_at: s.started_at.to_rfc3339(),
            completed_at: s.completed_at.map(|t| t.to_rfc3339()),
        })
        .collect();

    Ok(Json(responses))
}

/// POST /v1/workflow-runs/:run_id/events - Send event to workflow
pub async fn send_event(
    State(state): State<AppState>,
    Path(run_id): Path<String>,
    Json(req): Json<SendEventRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let run_id_parsed = run_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid run ID"))?;

    state.workflows.send_event(WorkflowEvent {
        run_id: WorkflowRunId(run_id_parsed),
        event_type: req.event_type,
        payload: req.payload,
    })?;

    Ok(Json(serde_json::json!({
        "received": true,
        "run_id": run_id
    })))
}
