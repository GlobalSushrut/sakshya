//! Workflow API - AI workflow orchestration with HITL support.

use axum::{
    routing::{get, post},
    Json, Router,
};
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing::info;

mod handlers;
mod state;
mod error;

use state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "workflow_api=debug,tower_http=debug".into()),
        )
        .init();

    let state = AppState::new();

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/v1/workflows", post(handlers::workflows::create_workflow))
        .route("/v1/workflows", get(handlers::workflows::list_workflows))
        .route("/v1/workflows/:workflow_id", get(handlers::workflows::get_workflow))
        .route("/v1/workflow-runs", post(handlers::workflows::trigger_run))
        .route("/v1/workflow-runs/:run_id", get(handlers::workflows::get_run))
        .route("/v1/workflow-runs/:run_id/steps", get(handlers::workflows::get_run_steps))
        .route("/v1/workflow-runs/:run_id/events", post(handlers::workflows::send_event))
        .route("/v1/approvals", get(handlers::approvals::list_pending))
        .route("/v1/approvals/:approval_id", post(handlers::approvals::submit_decision))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3003").await.unwrap();
    info!("Workflow API listening on http://0.0.0.0:3003");
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "workflow-api",
        "version": env!("CARGO_PKG_VERSION")
    }))
}
