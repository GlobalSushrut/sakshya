//! Case handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::error::ApiError;
use crate::state::AppState;
use sakshya_kernel::commands::{CreateCaseCommand, RenameCaseCommand, ChangeStatusCommand};
use sakshya_kernel::queries::{get_case as query_get_case, list_cases as query_list_cases};
use sakshya_types::CaseId;

#[derive(Debug, Serialize)]
pub struct CaseResponse {
    pub case_id: String,
    pub tenant_id: String,
    pub title: String,
    pub category: String,
    pub status: String,
    pub created_at: String,
    pub created_by: String,
    pub created_device_id: String,
}

#[derive(Debug, Serialize)]
pub struct CaseListResponse {
    pub cases: Vec<CaseResponse>,
    pub total: usize,
}

#[derive(Debug, Deserialize)]
pub struct CreateCaseRequest {
    pub title: String,
    pub category: String,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CreateCaseResponse {
    pub case_id: String,
    pub event_id: String,
}

/// GET /v1/cases - List all cases for the tenant.
pub async fn list_cases(
    State(state): State<Arc<AppState>>,
) -> Result<Json<CaseListResponse>, ApiError> {
    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let cases = query_list_cases(db.conn(), &state.tenant_id)?;

    let response = CaseListResponse {
        total: cases.len(),
        cases: cases
            .into_iter()
            .map(|c| CaseResponse {
                case_id: c.case_id.to_string(),
                tenant_id: c.tenant_id.to_string(),
                title: c.title,
                category: c.category,
                status: c.status,
                created_at: c.created_at.to_rfc3339(),
                created_by: c.created_by.to_string(),
                created_device_id: c.created_device_id.to_string(),
            })
            .collect(),
    };

    Ok(Json(response))
}

/// GET /v1/cases/:case_id - Get a single case.
pub async fn get_case(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
) -> Result<Json<CaseResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    let db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let case = query_get_case(db.conn(), &case_id)?;

    Ok(Json(CaseResponse {
        case_id: case.case_id.to_string(),
        tenant_id: case.tenant_id.to_string(),
        title: case.title,
        category: case.category,
        status: case.status,
        created_at: case.created_at.to_rfc3339(),
        created_by: case.created_by.to_string(),
        created_device_id: case.created_device_id.to_string(),
    }))
}

/// POST /v1/cases - Create a new case.
pub async fn create_case(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreateCaseRequest>,
) -> Result<Json<CreateCaseResponse>, ApiError> {
    let mut db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let ctx = state.append_context();

    let mut cmd = CreateCaseCommand::new(&req.title, &req.category);
    if let Some(status) = req.status {
        cmd = cmd.with_status(status);
    }

    let tx = db.transaction().map_err(|e| ApiError::internal(e.to_string()))?;
    let (case_id, event) = cmd.execute(&tx, &ctx)?;
    tx.commit().map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(CreateCaseResponse {
        case_id: case_id.to_string(),
        event_id: event.event_id.to_string(),
    }))
}

// ─────────────────────────────────────────────────────────────────────────────
// Case Updates
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct UpdateCaseRequest {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UpdateCaseResponse {
    pub case_id: String,
    pub event_id: String,
}

/// PATCH /v1/cases/:case_id - Update case title and/or status.
pub async fn update_case(
    State(state): State<Arc<AppState>>,
    Path(case_id): Path<String>,
    Json(req): Json<UpdateCaseRequest>,
) -> Result<Json<UpdateCaseResponse>, ApiError> {
    let case_id = CaseId::parse(&case_id)
        .map_err(|_| ApiError::bad_request("Invalid case ID format"))?;

    // At least one field must be provided
    if req.title.is_none() && req.status.is_none() {
        return Err(ApiError::bad_request("At least one of 'title' or 'status' must be provided"));
    }

    let mut db = state.db.lock().map_err(|e| ApiError::internal(e.to_string()))?;
    let ctx = state.append_context();

    let tx = db.transaction().map_err(|e| ApiError::internal(e.to_string()))?;
    
    let mut last_event_id = String::new();

    // Handle title update
    if let Some(new_title) = req.title {
        let cmd = RenameCaseCommand::new(case_id, &new_title);
        let event = cmd.execute(&tx, &ctx)?;
        last_event_id = event.event_id.to_string();
    }

    // Handle status update
    if let Some(new_status) = req.status {
        let cmd = ChangeStatusCommand::new(case_id, &new_status);
        let event = cmd.execute(&tx, &ctx)?;
        last_event_id = event.event_id.to_string();
    }

    tx.commit().map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(Json(UpdateCaseResponse {
        case_id: case_id.to_string(),
        event_id: last_event_id,
    }))
}
