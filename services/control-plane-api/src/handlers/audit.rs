//! Audit event handlers.

use axum::{
    extract::{Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_core::audit::AuditQueryFilter;
use platform_types::TenantId;

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct ListAuditEventsQuery {
    pub tenant_id: String,
    pub action: Option<String>,
    pub object_type: Option<String>,
    pub limit: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct AuditEventResponse {
    pub id: String,
    pub tenant_id: String,
    pub actor_id: String,
    pub action: String,
    pub object_type: String,
    pub object_ref: String,
    pub timestamp: String,
    pub event_hash: String,
}

/// GET /v1/audit-events - List audit events for a tenant
pub async fn list_audit_events(
    State(state): State<AppState>,
    Query(query): Query<ListAuditEventsQuery>,
) -> Result<Json<Vec<AuditEventResponse>>, ApiError> {
    let tenant_id = query.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;

    let filter = AuditQueryFilter {
        limit: query.limit,
        ..Default::default()
    };

    let events = state.audit.query(TenantId(tenant_id), filter);

    let responses: Vec<AuditEventResponse> = events
        .into_iter()
        .map(|e| AuditEventResponse {
            id: e.id.to_string(),
            tenant_id: e.tenant_id.to_string(),
            actor_id: e.actor_id.to_string(),
            action: format!("{:?}", e.action),
            object_type: format!("{:?}", e.object_type),
            object_ref: e.object_ref,
            timestamp: e.timestamp.to_rfc3339(),
            event_hash: e.event_hash,
        })
        .collect();

    Ok(Json(responses))
}
