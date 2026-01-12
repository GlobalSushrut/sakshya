//! Job API - Worker job submission and management.

use axum::{
    extract::{Path, State},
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
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "job_api=debug,tower_http=debug".into()),
        )
        .init();

    let state = AppState::new();

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/v1/jobs", post(handlers::jobs::submit_job))
        .route("/v1/jobs/:job_id", get(handlers::jobs::get_job))
        .route("/v1/jobs/:job_id/cancel", post(handlers::jobs::cancel_job))
        .route("/v1/cases/:case_id/jobs", get(handlers::jobs::list_jobs))
        .route("/v1/artifacts/:artifact_id", get(handlers::jobs::get_artifact))
        .route("/v1/artifacts/:artifact_id/provenance", get(handlers::jobs::get_provenance))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3002").await.unwrap();
    info!("Job API listening on http://0.0.0.0:3002");
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "job-api",
        "version": env!("CARGO_PKG_VERSION")
    }))
}
