//! Types for the AI Agents system.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use platform_memory::Citation;
use platform_types::TenantId;
use platform_workflows::WorkflowRunId;
use sakshya_types::CaseId;

/// Unique identifier for an agent run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AgentRunId(pub Ulid);

impl AgentRunId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for AgentRunId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for AgentRunId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// An agent run (execution of an AI agent).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRun {
    pub id: AgentRunId,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub workflow_run_id: Option<WorkflowRunId>,
    pub agent_type: AgentType,
    pub status: AgentRunStatus,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub model_id: String,
    pub system_prompt: String,
    pub user_prompt: String,
    pub response: Option<AgentResponse>,
    pub error: Option<String>,
    pub token_usage: TokenUsage,
    pub budget: TokenBudget,
}

/// Types of agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentType {
    /// Summarization agent
    Summarizer,
    /// Question answering agent
    QA,
    /// Entity extraction agent
    Extractor,
    /// Timeline analysis agent
    TimelineAnalyzer,
    /// Document review agent
    DocumentReviewer,
    /// Custom agent
    Custom(String),
}

/// Status of an agent run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentRunStatus {
    Running,
    WaitingForApproval,
    Completed,
    Failed,
    Cancelled,
    BudgetExceeded,
}

/// Response from an agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentResponse {
    pub content: String,
    pub citations: Vec<Citation>,
    pub tool_calls: Vec<ToolCallRecord>,
    pub reasoning_trace: Option<String>,
}

/// Token usage tracking.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub total_tokens: u64,
}

impl TokenUsage {
    pub fn add(&mut self, input: u64, output: u64) {
        self.input_tokens += input;
        self.output_tokens += output;
        self.total_tokens = self.input_tokens + self.output_tokens;
    }
}

/// Token budget for cost control.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenBudget {
    pub max_input_tokens: u64,
    pub max_output_tokens: u64,
    pub max_total_tokens: u64,
    pub max_tool_calls: u32,
}

impl Default for TokenBudget {
    fn default() -> Self {
        Self {
            max_input_tokens: 10_000,
            max_output_tokens: 4_000,
            max_total_tokens: 14_000,
            max_tool_calls: 10,
        }
    }
}

impl TokenBudget {
    pub fn is_exceeded(&self, usage: &TokenUsage, tool_calls: u32) -> bool {
        usage.input_tokens > self.max_input_tokens
            || usage.output_tokens > self.max_output_tokens
            || usage.total_tokens > self.max_total_tokens
            || tool_calls > self.max_tool_calls
    }
}

/// Record of a tool call made by an agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallRecord {
    pub id: Ulid,
    pub tool_name: String,
    pub inputs: serde_json::Value,
    pub outputs: Option<serde_json::Value>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub status: ToolCallStatus,
    pub error: Option<String>,
    pub required_approval: bool,
    pub approved_by: Option<platform_types::UserId>,
}

/// Status of a tool call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolCallStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Denied,
    WaitingForApproval,
}

/// Feedback on an agent run (for evaluation and improvement).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentFeedback {
    pub id: Ulid,
    pub run_id: AgentRunId,
    pub feedback_type: FeedbackType,
    pub rating: Option<i32>,
    pub comment: Option<String>,
    pub provided_by: platform_types::UserId,
    pub provided_at: DateTime<Utc>,
}

/// Types of feedback.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeedbackType {
    /// Overall quality rating
    Quality,
    /// Citation accuracy
    CitationAccuracy,
    /// Factual correctness
    Correctness,
    /// Helpfulness
    Helpfulness,
    /// Safety concern
    SafetyConcern,
}

/// Request to start an agent run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartAgentRequest {
    pub case_id: CaseId,
    pub agent_type: AgentType,
    pub model_id: String,
    pub system_prompt: Option<String>,
    pub user_prompt: String,
    pub workflow_run_id: Option<WorkflowRunId>,
    pub budget: Option<TokenBudget>,
    pub allowed_tools: Option<Vec<String>>,
    pub denied_tools: Option<Vec<String>>,
}

/// Request to provide feedback on an agent run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvideFeedbackRequest {
    pub run_id: AgentRunId,
    pub feedback_type: FeedbackType,
    pub rating: Option<i32>,
    pub comment: Option<String>,
}
