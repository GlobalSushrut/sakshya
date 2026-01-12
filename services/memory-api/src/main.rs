//! Memory API - AI Evidence Memory with citations.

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
                .unwrap_or_else(|_| "memory_api=debug,tower_http=debug".into()),
        )
        .init();

    let state = AppState::new();

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/v1/indexes", post(handlers::indexes::create_index))
        .route("/v1/indexes/:index_id", get(handlers::indexes::get_index))
        .route("/v1/indexes/:index_id/ingest", post(handlers::indexes::ingest))
        .route("/v1/query", post(handlers::query::query))
        .route("/v1/query/cited", post(handlers::query::query_with_citations))
        .route("/v1/citations/:chunk_id", get(handlers::query::get_citation))
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3004").await.unwrap();
    info!("Memory API listening on http://0.0.0.0:3004");
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "memory-api",
        "version": env!("CARGO_PKG_VERSION")
    }))
}
