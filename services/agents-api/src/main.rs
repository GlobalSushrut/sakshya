//! Agents API - Accountable AI agents with full traceability.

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
                .unwrap_or_else(|_| "agents_api=debug,tower_http=debug".into()),
        )
        .init();

    let state = AppState::new();

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/v1/agent-runs", post(handlers::agents::start_run))
        .route("/v1/agent-runs/:run_id", get(handlers::agents::get_run))
        .route("/v1/agent-runs/:run_id/feedback", post(handlers::agents::provide_feedback))
        .route("/v1/cases/:case_id/agent-runs", get(handlers::agents::list_runs))
        .route("/v1/tools", get(handlers::tools::list_tools))
        .route("/v1/tools/:tool_name", get(handlers::tools::get_tool))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3005").await.unwrap();
    info!("Agents API listening on http://0.0.0.0:3005");
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "agents-api",
        "version": env!("CARGO_PKG_VERSION")
    }))
}
