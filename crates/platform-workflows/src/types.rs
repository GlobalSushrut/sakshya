//! Workflow types for the AI workflow orchestrator.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use platform_types::TenantId;
use sakshya_types::CaseId;

/// Unique identifier for a workflow definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkflowId(pub Ulid);

impl WorkflowId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for WorkflowId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for WorkflowId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a workflow run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WorkflowRunId(pub Ulid);

impl WorkflowRunId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for WorkflowRunId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for WorkflowRunId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A workflow definition (DAG of nodes).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowDefinition {
    pub id: WorkflowId,
    pub tenant_id: TenantId,
    pub name: String,
    pub description: Option<String>,
    pub nodes: Vec<WorkflowNode>,
    pub edges: Vec<WorkflowEdge>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub version: u32,
    pub is_active: bool,
}

/// A node in the workflow DAG.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowNode {
    pub id: String,
    pub node_type: NodeType,
    pub name: String,
    pub config: serde_json::Value,
    /// Required permissions to execute this node
    pub required_permissions: Vec<String>,
    /// Data access scope (which case, which objects)
    pub data_scope: Option<DataScope>,
    /// Whether this node is deterministic
    pub is_deterministic: bool,
    /// Whether human approval is required before this node
    pub requires_approval: bool,
}

/// Types of workflow nodes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    /// Start node (entry point)
    Start,
    /// End node (exit point)
    End,
    
    /// Ingest evidence
    Ingest,
    
    /// Process with workers (OCR, transcription, etc.)
    Process,
    
    /// Extract information
    Extract,
    
    /// AI summarization
    Summarize,
    
    /// Request human approval (HITL gate)
    Approval,
    
    /// Generate export
    Export,
    
    /// Record release/handoff
    Release,
    
    /// Call AI agent
    Agent,
    
    /// Query evidence memory
    Query,
    
    /// Conditional branch
    Condition,
    
    /// Wait for external event
    WaitForEvent,
    
    /// Custom node
    Custom(String),
}

/// Data scope for a node (what evidence it can access).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataScope {
    pub case_ids: Vec<CaseId>,
    pub object_filters: Option<Vec<String>>,
    pub read_only: bool,
}

/// An edge connecting two nodes.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowEdge {
    pub from_node: String,
    pub to_node: String,
    pub condition: Option<String>,
}

/// A workflow run (execution instance).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowRun {
    pub id: WorkflowRunId,
    pub workflow_id: WorkflowId,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub status: WorkflowRunStatus,
    pub started_by: platform_types::UserId,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub current_node: Option<String>,
    pub context: serde_json::Value,
    pub error: Option<String>,
}

/// Status of a workflow run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkflowRunStatus {
    Running,
    Paused,
    WaitingForApproval,
    WaitingForEvent,
    Completed,
    Failed,
    Cancelled,
}

/// A step in a workflow run (execution trace).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowStep {
    pub id: Ulid,
    pub run_id: WorkflowRunId,
    pub node_id: String,
    pub node_type: NodeType,
    pub status: StepStatus,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    /// Input references (not raw data, for audit)
    pub inputs: serde_json::Value,
    /// Output references
    pub outputs: Option<serde_json::Value>,
    pub error: Option<String>,
}

/// Status of a workflow step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Skipped,
    WaitingForApproval,
}

/// Unique identifier for an approval request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ApprovalId(pub Ulid);

impl ApprovalId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for ApprovalId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for ApprovalId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// An approval request (HITL gate).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub id: ApprovalId,
    pub run_id: WorkflowRunId,
    pub step_id: Ulid,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub title: String,
    pub description: Option<String>,
    pub context: serde_json::Value,
    pub required_approvers: Vec<platform_types::UserId>,
    pub status: ApprovalStatus,
    pub created_at: DateTime<Utc>,
    pub decided_at: Option<DateTime<Utc>>,
    pub decided_by: Option<platform_types::UserId>,
    pub decision: Option<ApprovalDecision>,
    pub decision_reason: Option<String>,
}

/// Status of an approval request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalStatus {
    Pending,
    Approved,
    Rejected,
    NeedsMoreInfo,
    Expired,
    Cancelled,
}

/// Decision on an approval request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalDecision {
    Approve,
    Reject,
    NeedsMoreInfo,
}

/// Request to create a workflow.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateWorkflowRequest {
    pub name: String,
    pub description: Option<String>,
    pub nodes: Vec<WorkflowNode>,
    pub edges: Vec<WorkflowEdge>,
}

/// Request to trigger a workflow run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TriggerWorkflowRequest {
    pub workflow_id: WorkflowId,
    pub case_id: CaseId,
    pub initial_context: Option<serde_json::Value>,
}

/// Request to submit an approval decision.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitApprovalRequest {
    pub approval_id: ApprovalId,
    pub decision: ApprovalDecision,
    pub reason: Option<String>,
}

/// External event to send to a waiting workflow.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkflowEvent {
    pub run_id: WorkflowRunId,
    pub event_type: String,
    pub payload: serde_json::Value,
}
