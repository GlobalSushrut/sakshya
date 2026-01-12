//! Tenant management handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_types::{PricingPlan, Tenant, TenantId, TenantStatus};

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateTenantRequest {
    pub name: String,
    pub slug: String,
    pub plan: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TenantResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub plan: String,
    pub status: String,
    pub created_at: String,
}

impl From<Tenant> for TenantResponse {
    fn from(t: Tenant) -> Self {
        Self {
            id: t.id.to_string(),
            name: t.name,
            slug: t.slug,
            plan: format!("{:?}", t.plan).to_lowercase(),
            status: format!("{:?}", t.status).to_lowercase(),
            created_at: t.created_at.to_rfc3339(),
        }
    }
}

/// POST /v1/tenants - Create a new tenant
pub async fn create_tenant(
    State(state): State<AppState>,
    Json(req): Json<CreateTenantRequest>,
) -> Result<Json<TenantResponse>, ApiError> {
    let plan = match req.plan.as_deref() {
        Some("pro") => PricingPlan::Pro,
        Some("enterprise") => PricingPlan::Enterprise,
        _ => PricingPlan::Starter,
    };

    let now = chrono::Utc::now();
    let tenant = Tenant {
        id: TenantId::new(),
        name: req.name,
        slug: req.slug,
        created_at: now,
        updated_at: now,
        plan,
        status: TenantStatus::Active,
    };

    // Set plan limits in usage service
    state.usage.set_plan(tenant.id, tenant.plan);

    // In production, persist to database here

    Ok(Json(TenantResponse::from(tenant)))
}

/// GET /v1/tenants/:tenant_id - Get tenant by ID
pub async fn get_tenant(
    State(_state): State<AppState>,
    Path(tenant_id): Path<String>,
) -> Result<Json<TenantResponse>, ApiError> {
    // In production, fetch from database
    // For now, return a mock response
    let id = tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;

    let tenant = Tenant {
        id: TenantId(id),
        name: "Mock Tenant".to_string(),
        slug: "mock-tenant".to_string(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        plan: PricingPlan::Starter,
        status: TenantStatus::Active,
    };

    Ok(Json(TenantResponse::from(tenant)))
}
