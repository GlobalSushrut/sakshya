//! Control Plane API - Multi-tenant management, RBAC, audit, and billing.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing::info;

mod handlers;
mod state;
mod error;

use state::AppState;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "control_plane_api=debug,tower_http=debug".into()),
        )
        .init();

    // Create shared state
    let state = AppState::new();

    // Build router
    let app = Router::new()
        // Health check
        .route("/health", get(health_check))
        // Tenant management
        .route("/v1/tenants", post(handlers::tenants::create_tenant))
        .route("/v1/tenants/:tenant_id", get(handlers::tenants::get_tenant))
        // User management
        .route("/v1/users", post(handlers::users::create_user))
        .route("/v1/users/:user_id", get(handlers::users::get_user))
        .route("/v1/invites", post(handlers::users::create_invite))
        // Case permissions
        .route("/v1/cases/:case_id/permissions", post(handlers::permissions::grant_permission))
        .route("/v1/cases/:case_id/permissions", get(handlers::permissions::list_permissions))
        .route("/v1/cases/:case_id/shares", post(handlers::permissions::create_share_link))
        .route("/v1/shares/:token", get(handlers::permissions::validate_share))
        // Audit
        .route("/v1/audit-events", get(handlers::audit::list_audit_events))
        // Usage/Billing
        .route("/v1/usage-events", post(handlers::usage::record_usage))
        .route("/v1/usage/summary", get(handlers::usage::get_usage_summary))
        // Middleware
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state);

    // Start server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    info!("Control Plane API listening on http://0.0.0.0:3001");
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "control-plane-api",
        "version": env!("CARGO_PKG_VERSION")
    }))
}
