//! Agent execution trace for full auditability.
//!
//! Every agent run produces a trace that includes:
//! - Model ID and version
//! - System and user prompts
//! - All tool calls with inputs/outputs
//! - Final response with citations
//! - Token usage
//! - Approval decisions

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::{AgentRunId, AgentType, ToolCallRecord, TokenUsage};
use platform_memory::Citation;
use platform_types::TenantId;
use sakshya_types::CaseId;

/// Complete execution trace for an agent run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentTrace {
    pub id: Ulid,
    pub run_id: AgentRunId,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub agent_type: AgentType,
    pub created_at: DateTime<Utc>,
    
    /// Model information
    pub model: ModelInfo,
    
    /// Prompts
    pub system_prompt: String,
    pub user_prompt: String,
    
    /// Execution steps
    pub steps: Vec<TraceStep>,
    
    /// Final response
    pub final_response: Option<String>,
    pub citations: Vec<Citation>,
    
    /// Token usage
    pub token_usage: TokenUsage,
    
    /// Metadata
    pub metadata: serde_json::Value,
}

/// Model information for reproducibility.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub provider: String,
    pub model_id: String,
    pub model_version: Option<String>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<u32>,
}

impl ModelInfo {
    pub fn new(provider: impl Into<String>, model_id: impl Into<String>) -> Self {
        Self {
            provider: provider.into(),
            model_id: model_id.into(),
            model_version: None,
            temperature: None,
            max_tokens: None,
        }
    }

    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.model_version = Some(version.into());
        self
    }

    pub fn with_temperature(mut self, temp: f32) -> Self {
        self.temperature = Some(temp);
        self
    }
}

/// A step in the agent execution trace.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceStep {
    pub id: Ulid,
    pub step_type: TraceStepType,
    pub timestamp: DateTime<Utc>,
    pub duration_ms: Option<u64>,
    pub content: serde_json::Value,
}

/// Types of trace steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceStepType {
    /// LLM inference call
    LlmCall,
    /// Tool call
    ToolCall,
    /// Tool response
    ToolResponse,
    /// Approval request
    ApprovalRequest,
    /// Approval decision
    ApprovalDecision,
    /// Memory query
    MemoryQuery,
    /// Memory result
    MemoryResult,
    /// Reasoning step
    Reasoning,
    /// Error
    Error,
}

/// Builder for creating agent traces.
pub struct TraceBuilder {
    run_id: AgentRunId,
    tenant_id: TenantId,
    case_id: CaseId,
    agent_type: AgentType,
    model: ModelInfo,
    system_prompt: String,
    user_prompt: String,
    steps: Vec<TraceStep>,
    citations: Vec<Citation>,
    token_usage: TokenUsage,
    metadata: serde_json::Value,
}

impl TraceBuilder {
    pub fn new(
        run_id: AgentRunId,
        tenant_id: TenantId,
        case_id: CaseId,
        agent_type: AgentType,
        model: ModelInfo,
    ) -> Self {
        Self {
            run_id,
            tenant_id,
            case_id,
            agent_type,
            model,
            system_prompt: String::new(),
            user_prompt: String::new(),
            steps: Vec::new(),
            citations: Vec::new(),
            token_usage: TokenUsage::default(),
            metadata: serde_json::json!({}),
        }
    }

    pub fn system_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.system_prompt = prompt.into();
        self
    }

    pub fn user_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.user_prompt = prompt.into();
        self
    }

    pub fn add_step(&mut self, step_type: TraceStepType, content: serde_json::Value) {
        self.steps.push(TraceStep {
            id: Ulid::new(),
            step_type,
            timestamp: Utc::now(),
            duration_ms: None,
            content,
        });
    }

    pub fn add_llm_call(&mut self, prompt: &str, response: &str, tokens: (u64, u64)) {
        self.add_step(
            TraceStepType::LlmCall,
            serde_json::json!({
                "prompt": prompt,
                "response": response,
                "input_tokens": tokens.0,
                "output_tokens": tokens.1,
            }),
        );
        self.token_usage.add(tokens.0, tokens.1);
    }

    pub fn add_tool_call(&mut self, tool_name: &str, inputs: &serde_json::Value) {
        self.add_step(
            TraceStepType::ToolCall,
            serde_json::json!({
                "tool_name": tool_name,
                "inputs": inputs,
            }),
        );
    }

    pub fn add_tool_response(&mut self, tool_name: &str, outputs: &serde_json::Value) {
        self.add_step(
            TraceStepType::ToolResponse,
            serde_json::json!({
                "tool_name": tool_name,
                "outputs": outputs,
            }),
        );
    }

    pub fn add_memory_query(&mut self, query: &str) {
        self.add_step(
            TraceStepType::MemoryQuery,
            serde_json::json!({"query": query}),
        );
    }

    pub fn add_memory_result(&mut self, results: &[serde_json::Value]) {
        self.add_step(
            TraceStepType::MemoryResult,
            serde_json::json!({"results": results}),
        );
    }

    pub fn add_reasoning(&mut self, reasoning: &str) {
        self.add_step(
            TraceStepType::Reasoning,
            serde_json::json!({"reasoning": reasoning}),
        );
    }

    pub fn add_error(&mut self, error: &str) {
        self.add_step(
            TraceStepType::Error,
            serde_json::json!({"error": error}),
        );
    }

    pub fn add_citation(&mut self, citation: Citation) {
        self.citations.push(citation);
    }

    pub fn build(self, final_response: Option<String>) -> AgentTrace {
        AgentTrace {
            id: Ulid::new(),
            run_id: self.run_id,
            tenant_id: self.tenant_id,
            case_id: self.case_id,
            agent_type: self.agent_type,
            created_at: Utc::now(),
            model: self.model,
            system_prompt: self.system_prompt,
            user_prompt: self.user_prompt,
            steps: self.steps,
            final_response,
            citations: self.citations,
            token_usage: self.token_usage,
            metadata: self.metadata,
        }
    }
}

/// Export trace for external analysis (e.g., LangSmith-like tools).
impl AgentTrace {
    /// Export as JSON for external tools.
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Export as simplified format for debugging.
    pub fn to_debug_string(&self) -> String {
        let mut output = String::new();
        output.push_str(&format!("=== Agent Trace: {} ===\n", self.run_id));
        output.push_str(&format!("Model: {} ({})\n", self.model.model_id, self.model.provider));
        output.push_str(&format!("Tokens: {} in, {} out\n", 
            self.token_usage.input_tokens, self.token_usage.output_tokens));
        output.push_str("\n--- Steps ---\n");
        
        for (i, step) in self.steps.iter().enumerate() {
            output.push_str(&format!("{}. {:?}: {}\n", 
                i + 1, 
                step.step_type,
                serde_json::to_string(&step.content).unwrap_or_default()
            ));
        }

        if let Some(ref response) = self.final_response {
            output.push_str(&format!("\n--- Response ---\n{}\n", response));
        }

        if !self.citations.is_empty() {
            output.push_str(&format!("\n--- Citations ({}) ---\n", self.citations.len()));
            for citation in &self.citations {
                output.push_str(&format!("- {:?}: {}\n", citation.source_type, citation.source_ref));
            }
        }

        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trace_builder() {
        let run_id = AgentRunId::new();
        let tenant_id = TenantId::new();
        let case_id = CaseId::new();

        let mut builder = TraceBuilder::new(
            run_id,
            tenant_id,
            case_id,
            AgentType::QA,
            ModelInfo::new("openai", "gpt-4").with_temperature(0.7),
        )
        .system_prompt("You are a helpful assistant.")
        .user_prompt("What is in the contract?");

        builder.add_memory_query("contract terms");
        builder.add_memory_result(&[serde_json::json!({"content": "The contract states..."})]);
        builder.add_llm_call(
            "Based on the context...",
            "The contract contains...",
            (500, 200),
        );

        let trace = builder.build(Some("The contract contains payment terms.".to_string()));

        assert_eq!(trace.steps.len(), 3);
        assert_eq!(trace.token_usage.total_tokens, 700);
        assert!(trace.final_response.is_some());
    }
}
