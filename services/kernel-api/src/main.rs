//! Kernel API - Local HTTP interface to the SĀKSHYA kernel.
//!
//! This service exposes the offline-first kernel operations (cases, events, objects,
//! versions, exports, releases) over HTTP for the Next.js UI to consume.

use axum::{
    routing::{get, patch, post},
    Json, Router,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing::info;

mod error;
mod handlers;
mod state;

use state::AppState;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "kernel_api=debug,tower_http=debug".into()),
        )
        .init();

    let state = AppState::from_env().expect("Failed to initialize kernel state");

    let app = Router::new()
        // Health
        .route("/health", get(health_check))
        // Cases
        .route("/v1/cases", get(handlers::cases::list_cases))
        .route("/v1/cases", post(handlers::cases::create_case))
        .route("/v1/cases/{case_id}", get(handlers::cases::get_case))
        .route("/v1/cases/{case_id}", patch(handlers::cases::update_case))
        // Events
        .route("/v1/cases/{case_id}/events", get(handlers::events::list_events))
        // Objects
        .route("/v1/cases/{case_id}/objects", get(handlers::objects::list_objects))
        .route(
            "/v1/cases/{case_id}/objects/{object_id}",
            get(handlers::objects::get_object),
        )
        .route("/v1/cases/{case_id}/objects", post(handlers::objects::upload_object))
        .route(
            "/v1/cases/{case_id}/objects/{object_id}/metadata",
            post(handlers::records::record_evidence_metadata),
        )
        .route("/v1/objects/{object_id}/download", get(handlers::objects::download_object))
        // Notes / Milestones / Communications
        .route("/v1/cases/{case_id}/notes", post(handlers::records::add_note))
        .route("/v1/cases/{case_id}/milestones", post(handlers::records::add_milestone))
        .route("/v1/cases/{case_id}/communications", post(handlers::records::add_communication))
        // Versions
        .route("/v1/cases/{case_id}/versions", get(handlers::versions::list_versions))
        .route(
            "/v1/cases/{case_id}/versions/{version_id}",
            get(handlers::versions::get_version),
        )
        .route("/v1/cases/{case_id}/versions", post(handlers::versions::create_version))
        // Exports
        .route("/v1/cases/{case_id}/exports", get(handlers::exports::list_exports))
        .route(
            "/v1/cases/{case_id}/exports/{export_id}",
            get(handlers::exports::get_export),
        )
        .route("/v1/cases/{case_id}/exports", post(handlers::exports::generate_export))
        // Releases
        .route("/v1/cases/{case_id}/releases", post(handlers::releases::record_release))
        // System info
        .route("/v1/system", get(handlers::system::get_system_info))
        // Middleware
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive())
        .with_state(Arc::new(state));

    let bind_addr = std::env::var("KERNEL_API_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3006".to_string());
    let listener = tokio::net::TcpListener::bind(&bind_addr).await.unwrap();
    info!("Kernel API listening on http://{}", bind_addr);
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "kernel-api",
        "version": env!("CARGO_PKG_VERSION")
    }))
}
