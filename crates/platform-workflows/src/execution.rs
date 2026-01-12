//! Workflow execution engine with durable execution and HITL support.

use chrono::Utc;
use serde_json::json;
use ulid::Ulid;

use crate::{
    ApprovalDecision, ApprovalId, ApprovalRequest, ApprovalStatus, NodeType, StepStatus,
    WorkflowDefinition, WorkflowRun, WorkflowRunId, WorkflowRunStatus, WorkflowStep,
};
use platform_types::{TenantId, UserId};
use sakshya_types::CaseId;

/// Execution context for a workflow run.
#[derive(Debug, Clone)]
pub struct ExecutionContext {
    pub run_id: WorkflowRunId,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub actor_id: UserId,
    pub variables: serde_json::Value,
    pub current_node: Option<String>,
}

impl ExecutionContext {
    pub fn new(
        run_id: WorkflowRunId,
        tenant_id: TenantId,
        case_id: CaseId,
        actor_id: UserId,
    ) -> Self {
        Self {
            run_id,
            tenant_id,
            case_id,
            actor_id,
            variables: json!({}),
            current_node: None,
        }
    }

    pub fn set_variable(&mut self, key: &str, value: serde_json::Value) {
        if let Some(obj) = self.variables.as_object_mut() {
            obj.insert(key.to_string(), value);
        }
    }

    pub fn get_variable(&self, key: &str) -> Option<&serde_json::Value> {
        self.variables.get(key)
    }
}

/// Result of executing a workflow step.
#[derive(Debug)]
pub enum StepResult {
    /// Step completed successfully, continue to next node
    Continue {
        outputs: serde_json::Value,
        next_node: Option<String>,
    },
    /// Step requires human approval before continuing
    WaitForApproval {
        approval_id: ApprovalId,
        title: String,
        context: serde_json::Value,
    },
    /// Step is waiting for an external event
    WaitForEvent {
        event_type: String,
        timeout_seconds: Option<u64>,
    },
    /// Step failed
    Failed { error: String },
    /// Workflow completed
    Completed { final_outputs: serde_json::Value },
}

/// Trait for node executors.
pub trait NodeExecutor: Send + Sync {
    fn execute(
        &self,
        node: &crate::WorkflowNode,
        context: &mut ExecutionContext,
        inputs: serde_json::Value,
    ) -> StepResult;
}

/// Default executor for start nodes.
pub struct StartNodeExecutor;

impl NodeExecutor for StartNodeExecutor {
    fn execute(
        &self,
        _node: &crate::WorkflowNode,
        _context: &mut ExecutionContext,
        inputs: serde_json::Value,
    ) -> StepResult {
        StepResult::Continue {
            outputs: inputs,
            next_node: None, // Will be determined by edges
        }
    }
}

/// Default executor for end nodes.
pub struct EndNodeExecutor;

impl NodeExecutor for EndNodeExecutor {
    fn execute(
        &self,
        _node: &crate::WorkflowNode,
        context: &mut ExecutionContext,
        _inputs: serde_json::Value,
    ) -> StepResult {
        StepResult::Completed {
            final_outputs: context.variables.clone(),
        }
    }
}

/// Executor for approval nodes (HITL gates).
pub struct ApprovalNodeExecutor;

impl NodeExecutor for ApprovalNodeExecutor {
    fn execute(
        &self,
        node: &crate::WorkflowNode,
        context: &mut ExecutionContext,
        inputs: serde_json::Value,
    ) -> StepResult {
        let title = node
            .config
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Approval Required")
            .to_string();

        let approval_context = json!({
            "node_id": node.id,
            "node_name": node.name,
            "inputs": inputs,
            "case_id": context.case_id.to_string(),
        });

        StepResult::WaitForApproval {
            approval_id: ApprovalId::new(),
            title,
            context: approval_context,
        }
    }
}

/// Executor for wait-for-event nodes.
pub struct WaitForEventExecutor;

impl NodeExecutor for WaitForEventExecutor {
    fn execute(
        &self,
        node: &crate::WorkflowNode,
        _context: &mut ExecutionContext,
        _inputs: serde_json::Value,
    ) -> StepResult {
        let event_type = node
            .config
            .get("event_type")
            .and_then(|v| v.as_str())
            .unwrap_or("external_event")
            .to_string();

        let timeout = node
            .config
            .get("timeout_seconds")
            .and_then(|v| v.as_u64());

        StepResult::WaitForEvent {
            event_type,
            timeout_seconds: timeout,
        }
    }
}

/// Create a workflow step record for audit trail.
pub fn create_step_record(
    run_id: WorkflowRunId,
    node: &crate::WorkflowNode,
    inputs: serde_json::Value,
) -> WorkflowStep {
    WorkflowStep {
        id: Ulid::new(),
        run_id,
        node_id: node.id.clone(),
        node_type: node.node_type.clone(),
        status: StepStatus::Running,
        started_at: Utc::now(),
        completed_at: None,
        inputs,
        outputs: None,
        error: None,
    }
}

/// Update step record with result.
pub fn complete_step_record(step: &mut WorkflowStep, result: &StepResult) {
    step.completed_at = Some(Utc::now());
    match result {
        StepResult::Continue { outputs, .. } => {
            step.status = StepStatus::Completed;
            step.outputs = Some(outputs.clone());
        }
        StepResult::WaitForApproval { .. } => {
            step.status = StepStatus::WaitingForApproval;
        }
        StepResult::WaitForEvent { .. } => {
            step.status = StepStatus::Pending;
        }
        StepResult::Failed { error } => {
            step.status = StepStatus::Failed;
            step.error = Some(error.clone());
        }
        StepResult::Completed { final_outputs } => {
            step.status = StepStatus::Completed;
            step.outputs = Some(final_outputs.clone());
        }
    }
}

/// Find the next node to execute based on edges.
pub fn find_next_node(
    workflow: &WorkflowDefinition,
    current_node_id: &str,
    context: &ExecutionContext,
) -> Option<String> {
    for edge in &workflow.edges {
        if edge.from_node == current_node_id {
            // Check condition if present
            if let Some(ref condition) = edge.condition {
                // Simple condition evaluation (in production, use a proper expression evaluator)
                if condition == "true" || evaluate_condition(condition, context) {
                    return Some(edge.to_node.clone());
                }
            } else {
                return Some(edge.to_node.clone());
            }
        }
    }
    None
}

/// Simple condition evaluator (placeholder for production implementation).
fn evaluate_condition(condition: &str, context: &ExecutionContext) -> bool {
    // In production, use a proper expression language
    // For now, just check if a variable exists and is truthy
    if let Some(value) = context.get_variable(condition) {
        match value {
            serde_json::Value::Bool(b) => *b,
            serde_json::Value::Null => false,
            _ => true,
        }
    } else {
        false
    }
}

/// Create an approval request for a HITL gate.
pub fn create_approval_request(
    run_id: WorkflowRunId,
    step_id: Ulid,
    tenant_id: TenantId,
    case_id: CaseId,
    approval_id: ApprovalId,
    title: String,
    context: serde_json::Value,
    required_approvers: Vec<UserId>,
) -> ApprovalRequest {
    ApprovalRequest {
        id: approval_id,
        run_id,
        step_id,
        tenant_id,
        case_id,
        title,
        description: None,
        context,
        required_approvers,
        status: ApprovalStatus::Pending,
        created_at: Utc::now(),
        decided_at: None,
        decided_by: None,
        decision: None,
        decision_reason: None,
    }
}

/// Process an approval decision.
pub fn process_approval_decision(
    approval: &mut ApprovalRequest,
    decision: ApprovalDecision,
    decided_by: UserId,
    reason: Option<String>,
) {
    approval.decided_at = Some(Utc::now());
    approval.decided_by = Some(decided_by);
    approval.decision = Some(decision);
    approval.decision_reason = reason;
    approval.status = match decision {
        ApprovalDecision::Approve => ApprovalStatus::Approved,
        ApprovalDecision::Reject => ApprovalStatus::Rejected,
        ApprovalDecision::NeedsMoreInfo => ApprovalStatus::NeedsMoreInfo,
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WorkflowNode;

    #[test]
    fn test_execution_context() {
        let mut ctx = ExecutionContext::new(
            WorkflowRunId::new(),
            TenantId::new(),
            CaseId::new(),
            UserId::new(),
        );

        ctx.set_variable("test_key", json!("test_value"));
        assert_eq!(
            ctx.get_variable("test_key"),
            Some(&json!("test_value"))
        );
    }

    #[test]
    fn test_start_node_executor() {
        let executor = StartNodeExecutor;
        let node = WorkflowNode {
            id: "start".to_string(),
            node_type: NodeType::Start,
            name: "Start".to_string(),
            config: json!({}),
            required_permissions: vec![],
            data_scope: None,
            is_deterministic: true,
            requires_approval: false,
        };

        let mut ctx = ExecutionContext::new(
            WorkflowRunId::new(),
            TenantId::new(),
            CaseId::new(),
            UserId::new(),
        );

        let result = executor.execute(&node, &mut ctx, json!({"input": "data"}));
        
        match result {
            StepResult::Continue { outputs, .. } => {
                assert_eq!(outputs, json!({"input": "data"}));
            }
            _ => panic!("Expected Continue result"),
        }
    }

    #[test]
    fn test_approval_node_executor() {
        let executor = ApprovalNodeExecutor;
        let node = WorkflowNode {
            id: "approval".to_string(),
            node_type: NodeType::Approval,
            name: "Review Required".to_string(),
            config: json!({"title": "Please review this action"}),
            required_permissions: vec![],
            data_scope: None,
            is_deterministic: false,
            requires_approval: true,
        };

        let mut ctx = ExecutionContext::new(
            WorkflowRunId::new(),
            TenantId::new(),
            CaseId::new(),
            UserId::new(),
        );

        let result = executor.execute(&node, &mut ctx, json!({}));
        
        match result {
            StepResult::WaitForApproval { title, .. } => {
                assert_eq!(title, "Please review this action");
            }
            _ => panic!("Expected WaitForApproval result"),
        }
    }
}
