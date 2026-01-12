//! Tool definitions and gateway for AI agents.
//!
//! Tools are the actions agents can take. Each tool has:
//! - A name and description
//! - Input/output schema
//! - Risk level (determines if approval is needed)
//! - Audit requirements

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Definition of a tool available to agents.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: serde_json::Value,
    pub output_schema: serde_json::Value,
    pub risk_level: RiskLevel,
    pub requires_approval: bool,
    pub allowed_data_scopes: Vec<DataScope>,
}

/// Risk level of a tool (determines approval requirements).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RiskLevel {
    /// Read-only, no side effects
    Low,
    /// May modify case data
    Medium,
    /// External actions, irreversible changes
    High,
    /// Critical actions requiring multiple approvals
    Critical,
}

impl Default for RiskLevel {
    fn default() -> Self {
        Self::Low
    }
}

/// Data scope a tool can access.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DataScope {
    /// Can read case events
    ReadEvents,
    /// Can read case objects
    ReadObjects,
    /// Can read notes
    ReadNotes,
    /// Can query memory
    QueryMemory,
    /// Can write notes
    WriteNotes,
    /// Can trigger workflows
    TriggerWorkflows,
    /// Can submit jobs
    SubmitJobs,
    /// Can make external API calls
    ExternalApi,
}

/// Registry of available tools.
#[derive(Debug, Default)]
pub struct ToolRegistry {
    tools: HashMap<String, ToolDefinition>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        let mut registry = Self::default();
        registry.register_builtin_tools();
        registry
    }

    fn register_builtin_tools(&mut self) {
        // Query memory tool
        self.register(ToolDefinition {
            name: "query_memory".to_string(),
            description: "Search the case memory for relevant information".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "query": {"type": "string", "description": "Search query"},
                    "limit": {"type": "integer", "description": "Max results"}
                },
                "required": ["query"]
            }),
            output_schema: serde_json::json!({
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "content": {"type": "string"},
                        "citation": {"type": "object"}
                    }
                }
            }),
            risk_level: RiskLevel::Low,
            requires_approval: false,
            allowed_data_scopes: vec![DataScope::QueryMemory],
        });

        // Read event tool
        self.register(ToolDefinition {
            name: "read_event".to_string(),
            description: "Read a specific event from the case log".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "event_id": {"type": "string", "description": "Event ID to read"}
                },
                "required": ["event_id"]
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "event": {"type": "object"}
                }
            }),
            risk_level: RiskLevel::Low,
            requires_approval: false,
            allowed_data_scopes: vec![DataScope::ReadEvents],
        });

        // Read object tool
        self.register(ToolDefinition {
            name: "read_object".to_string(),
            description: "Read metadata and content of a case object".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "object_hash": {"type": "string", "description": "Object hash"}
                },
                "required": ["object_hash"]
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "metadata": {"type": "object"},
                    "content_preview": {"type": "string"}
                }
            }),
            risk_level: RiskLevel::Low,
            requires_approval: false,
            allowed_data_scopes: vec![DataScope::ReadObjects],
        });

        // Add note tool
        self.register(ToolDefinition {
            name: "add_note".to_string(),
            description: "Add a note to the case".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "title": {"type": "string"},
                    "content": {"type": "string"},
                    "tags": {"type": "array", "items": {"type": "string"}}
                },
                "required": ["title", "content"]
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "note_id": {"type": "string"}
                }
            }),
            risk_level: RiskLevel::Medium,
            requires_approval: true,
            allowed_data_scopes: vec![DataScope::WriteNotes],
        });

        // Submit job tool
        self.register(ToolDefinition {
            name: "submit_job".to_string(),
            description: "Submit a processing job (OCR, transcription, etc.)".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "operation": {"type": "string"},
                    "object_hash": {"type": "string"}
                },
                "required": ["operation", "object_hash"]
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "job_id": {"type": "string"}
                }
            }),
            risk_level: RiskLevel::Medium,
            requires_approval: true,
            allowed_data_scopes: vec![DataScope::SubmitJobs],
        });

        // Trigger workflow tool
        self.register(ToolDefinition {
            name: "trigger_workflow".to_string(),
            description: "Trigger a workflow execution".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "workflow_id": {"type": "string"},
                    "context": {"type": "object"}
                },
                "required": ["workflow_id"]
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "run_id": {"type": "string"}
                }
            }),
            risk_level: RiskLevel::High,
            requires_approval: true,
            allowed_data_scopes: vec![DataScope::TriggerWorkflows],
        });

        // External API call tool
        self.register(ToolDefinition {
            name: "external_api".to_string(),
            description: "Make an external API call (requires approval)".to_string(),
            input_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "url": {"type": "string"},
                    "method": {"type": "string"},
                    "body": {"type": "object"}
                },
                "required": ["url", "method"]
            }),
            output_schema: serde_json::json!({
                "type": "object",
                "properties": {
                    "status": {"type": "integer"},
                    "body": {"type": "object"}
                }
            }),
            risk_level: RiskLevel::Critical,
            requires_approval: true,
            allowed_data_scopes: vec![DataScope::ExternalApi],
        });
    }

    pub fn register(&mut self, tool: ToolDefinition) {
        self.tools.insert(tool.name.clone(), tool);
    }

    pub fn get(&self, name: &str) -> Option<&ToolDefinition> {
        self.tools.get(name)
    }

    pub fn list(&self) -> Vec<&ToolDefinition> {
        self.tools.values().collect()
    }

    pub fn list_by_risk(&self, max_risk: RiskLevel) -> Vec<&ToolDefinition> {
        self.tools
            .values()
            .filter(|t| t.risk_level <= max_risk)
            .collect()
    }

    /// Check if a tool call is allowed based on allowlist/denylist.
    pub fn is_allowed(
        &self,
        tool_name: &str,
        allowed: Option<&[String]>,
        denied: Option<&[String]>,
    ) -> bool {
        // Check denylist first
        if let Some(denied) = denied {
            if denied.contains(&tool_name.to_string()) {
                return false;
            }
        }

        // Check allowlist
        if let Some(allowed) = allowed {
            return allowed.contains(&tool_name.to_string());
        }

        // Default: allow if not denied
        true
    }
}

/// Tool call request from an agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallRequest {
    pub tool_name: String,
    pub inputs: serde_json::Value,
}

/// Tool call response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallResponse {
    pub success: bool,
    pub outputs: Option<serde_json::Value>,
    pub error: Option<String>,
    pub required_approval: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_registry() {
        let registry = ToolRegistry::new();

        // Check builtin tools exist
        assert!(registry.get("query_memory").is_some());
        assert!(registry.get("add_note").is_some());
        assert!(registry.get("trigger_workflow").is_some());

        // Check risk levels
        let low_risk = registry.list_by_risk(RiskLevel::Low);
        assert!(low_risk.iter().all(|t| t.risk_level == RiskLevel::Low));
    }

    #[test]
    fn test_allowlist_denylist() {
        let registry = ToolRegistry::new();

        // No restrictions
        assert!(registry.is_allowed("query_memory", None, None));

        // Allowlist only
        let allowed = vec!["query_memory".to_string()];
        assert!(registry.is_allowed("query_memory", Some(&allowed), None));
        assert!(!registry.is_allowed("add_note", Some(&allowed), None));

        // Denylist only
        let denied = vec!["external_api".to_string()];
        assert!(registry.is_allowed("query_memory", None, Some(&denied)));
        assert!(!registry.is_allowed("external_api", None, Some(&denied)));

        // Both (denylist takes precedence)
        let allowed = vec!["query_memory".to_string(), "external_api".to_string()];
        let denied = vec!["external_api".to_string()];
        assert!(registry.is_allowed("query_memory", Some(&allowed), Some(&denied)));
        assert!(!registry.is_allowed("external_api", Some(&allowed), Some(&denied)));
    }
}
