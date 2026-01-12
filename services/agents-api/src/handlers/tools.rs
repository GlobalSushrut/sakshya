//! Tool handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct ToolResponse {
    pub name: String,
    pub description: String,
    pub risk_level: String,
    pub requires_approval: bool,
    pub input_schema: serde_json::Value,
    pub output_schema: serde_json::Value,
}

/// GET /v1/tools - List available tools
pub async fn list_tools(
    State(state): State<AppState>,
) -> Json<Vec<ToolResponse>> {
    let tools = state.agents.tool_registry().list();

    let responses: Vec<ToolResponse> = tools
        .into_iter()
        .map(|t| ToolResponse {
            name: t.name.clone(),
            description: t.description.clone(),
            risk_level: format!("{:?}", t.risk_level).to_lowercase(),
            requires_approval: t.requires_approval,
            input_schema: t.input_schema.clone(),
            output_schema: t.output_schema.clone(),
        })
        .collect();

    Json(responses)
}

/// GET /v1/tools/:tool_name - Get tool details
pub async fn get_tool(
    State(state): State<AppState>,
    Path(tool_name): Path<String>,
) -> Result<Json<ToolResponse>, ApiError> {
    let tool = state.agents.tool_registry().get(&tool_name)
        .ok_or_else(|| ApiError::not_found("Tool not found"))?;

    Ok(Json(ToolResponse {
        name: tool.name.clone(),
        description: tool.description.clone(),
        risk_level: format!("{:?}", tool.risk_level).to_lowercase(),
        requires_approval: tool.requires_approval,
        input_schema: tool.input_schema.clone(),
        output_schema: tool.output_schema.clone(),
    }))
}
