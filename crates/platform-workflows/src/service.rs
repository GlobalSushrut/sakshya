//! Workflow service for managing workflow definitions and runs.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tracing::{info, warn, instrument};

use platform_core::{AuditService, UsageService};
use platform_types::{AuditAction, ObjectType, TenantId, UsageMeter, UsageUnit, UserId};

use crate::{
    ApprovalDecision, ApprovalId, ApprovalRequest, ApprovalStatus, CreateWorkflowRequest,
    NodeType, StepStatus, SubmitApprovalRequest, TriggerWorkflowRequest, WorkflowDefinition,
    WorkflowEdge, WorkflowEvent, WorkflowId, WorkflowNode, WorkflowRun, WorkflowRunId,
    WorkflowRunStatus, WorkflowStep,
};
use sakshya_types::CaseId;

/// Service for managing workflows.
pub struct WorkflowService {
    definitions: Arc<RwLock<HashMap<WorkflowId, WorkflowDefinition>>>,
    runs: Arc<RwLock<HashMap<WorkflowRunId, WorkflowRun>>>,
    steps: Arc<RwLock<Vec<WorkflowStep>>>,
    approvals: Arc<RwLock<HashMap<ApprovalId, ApprovalRequest>>>,
    audit: Arc<AuditService>,
    usage: Arc<UsageService>,
}

impl WorkflowService {
    pub fn new(audit: Arc<AuditService>, usage: Arc<UsageService>) -> Self {
        Self {
            definitions: Arc::new(RwLock::new(HashMap::new())),
            runs: Arc::new(RwLock::new(HashMap::new())),
            steps: Arc::new(RwLock::new(Vec::new())),
            approvals: Arc::new(RwLock::new(HashMap::new())),
            audit,
            usage,
        }
    }

    /// Create a new workflow definition.
    #[instrument(skip(self, request), fields(name = %request.name))]
    pub fn create_workflow(
        &self,
        tenant_id: TenantId,
        actor_id: UserId,
        request: CreateWorkflowRequest,
    ) -> WorkflowId {
        let workflow_id = WorkflowId::new();
        let now = chrono::Utc::now();

        let definition = WorkflowDefinition {
            id: workflow_id,
            tenant_id,
            name: request.name.clone(),
            description: request.description,
            nodes: request.nodes,
            edges: request.edges,
            created_at: now,
            updated_at: now,
            version: 1,
            is_active: true,
        };

        {
            let mut defs = self.definitions.write().unwrap();
            defs.insert(workflow_id, definition);
        }

        self.audit.record(
            tenant_id,
            actor_id,
            AuditAction::WorkflowCreated,
            ObjectType::Workflow,
            workflow_id.to_string(),
            Some(serde_json::json!({"name": request.name})),
        );

        info!(workflow_id = %workflow_id, "Workflow created");

        workflow_id
    }

    /// Get a workflow definition.
    pub fn get_workflow(&self, workflow_id: WorkflowId) -> Option<WorkflowDefinition> {
        let defs = self.definitions.read().unwrap();
        defs.get(&workflow_id).cloned()
    }

    /// List workflows for a tenant.
    pub fn list_workflows(&self, tenant_id: TenantId) -> Vec<WorkflowDefinition> {
        let defs = self.definitions.read().unwrap();
        defs.values()
            .filter(|w| w.tenant_id == tenant_id)
            .cloned()
            .collect()
    }

    /// Trigger a workflow run.
    #[instrument(skip(self, request))]
    pub fn trigger_run(
        &self,
        tenant_id: TenantId,
        actor_id: UserId,
        request: TriggerWorkflowRequest,
    ) -> Result<WorkflowRunId, WorkflowError> {
        // Verify workflow exists
        let workflow = {
            let defs = self.definitions.read().unwrap();
            defs.get(&request.workflow_id)
                .cloned()
                .ok_or(WorkflowError::NotFound)?
        };

        if !workflow.is_active {
            return Err(WorkflowError::Inactive);
        }

        let run_id = WorkflowRunId::new();
        let run = WorkflowRun {
            id: run_id,
            workflow_id: request.workflow_id,
            tenant_id,
            case_id: request.case_id,
            status: WorkflowRunStatus::Running,
            started_by: actor_id,
            started_at: chrono::Utc::now(),
            completed_at: None,
            current_node: workflow.nodes.first().map(|n| n.id.clone()),
            context: request.initial_context.unwrap_or(serde_json::json!({})),
            error: None,
        };

        {
            let mut runs = self.runs.write().unwrap();
            runs.insert(run_id, run);
        }

        // Record usage
        self.usage.record(
            tenant_id,
            UsageMeter::WorkflowExecutions,
            1.0,
            UsageUnit::Count,
        );

        self.audit.record(
            tenant_id,
            actor_id,
            AuditAction::WorkflowRunStarted,
            ObjectType::WorkflowRun,
            run_id.to_string(),
            Some(serde_json::json!({
                "workflow_id": request.workflow_id.to_string(),
                "case_id": request.case_id.to_string(),
            })),
        );

        info!(run_id = %run_id, workflow_id = %request.workflow_id, "Workflow run started");

        Ok(run_id)
    }

    /// Get a workflow run.
    pub fn get_run(&self, run_id: WorkflowRunId) -> Option<WorkflowRun> {
        let runs = self.runs.read().unwrap();
        runs.get(&run_id).cloned()
    }

    /// Get steps for a workflow run (execution trace).
    pub fn get_run_steps(&self, run_id: WorkflowRunId) -> Vec<WorkflowStep> {
        let steps = self.steps.read().unwrap();
        steps
            .iter()
            .filter(|s| s.run_id == run_id)
            .cloned()
            .collect()
    }

    /// List runs for a case.
    pub fn list_runs(&self, tenant_id: TenantId, case_id: CaseId) -> Vec<WorkflowRun> {
        let runs = self.runs.read().unwrap();
        runs.values()
            .filter(|r| r.tenant_id == tenant_id && r.case_id == case_id)
            .cloned()
            .collect()
    }

    /// Record a step execution.
    pub fn record_step(&self, step: WorkflowStep) {
        let mut steps = self.steps.write().unwrap();
        steps.push(step);

        // Record usage for workflow steps
        self.usage.record(
            TenantId::new(), // Would get from step context in production
            UsageMeter::WorkflowSteps,
            1.0,
            UsageUnit::Count,
        );
    }

    /// Create an approval request (HITL gate).
    #[instrument(skip(self))]
    pub fn create_approval(
        &self,
        run_id: WorkflowRunId,
        step_id: ulid::Ulid,
        tenant_id: TenantId,
        case_id: CaseId,
        title: String,
        context: serde_json::Value,
        required_approvers: Vec<UserId>,
    ) -> ApprovalId {
        let approval_id = ApprovalId::new();
        let approval = ApprovalRequest {
            id: approval_id,
            run_id,
            step_id,
            tenant_id,
            case_id,
            title: title.clone(),
            description: None,
            context,
            required_approvers: required_approvers.clone(),
            status: ApprovalStatus::Pending,
            created_at: chrono::Utc::now(),
            decided_at: None,
            decided_by: None,
            decision: None,
            decision_reason: None,
        };

        {
            let mut approvals = self.approvals.write().unwrap();
            approvals.insert(approval_id, approval);
        }

        // Update run status
        {
            let mut runs = self.runs.write().unwrap();
            if let Some(run) = runs.get_mut(&run_id) {
                run.status = WorkflowRunStatus::WaitingForApproval;
            }
        }

        // Record usage
        self.usage.record(
            tenant_id,
            UsageMeter::ApprovalRequests,
            1.0,
            UsageUnit::Count,
        );

        info!(approval_id = %approval_id, "Approval request created");

        approval_id
    }

    /// Get an approval request.
    pub fn get_approval(&self, approval_id: ApprovalId) -> Option<ApprovalRequest> {
        let approvals = self.approvals.read().unwrap();
        approvals.get(&approval_id).cloned()
    }

    /// List pending approvals for a user.
    pub fn list_pending_approvals(&self, tenant_id: TenantId, user_id: UserId) -> Vec<ApprovalRequest> {
        let approvals = self.approvals.read().unwrap();
        approvals
            .values()
            .filter(|a| {
                a.tenant_id == tenant_id
                    && a.status == ApprovalStatus::Pending
                    && a.required_approvers.contains(&user_id)
            })
            .cloned()
            .collect()
    }

    /// Submit an approval decision.
    #[instrument(skip(self))]
    pub fn submit_approval(
        &self,
        actor_id: UserId,
        request: SubmitApprovalRequest,
    ) -> Result<(), WorkflowError> {
        let mut approvals = self.approvals.write().unwrap();
        let approval = approvals
            .get_mut(&request.approval_id)
            .ok_or(WorkflowError::ApprovalNotFound)?;

        if approval.status != ApprovalStatus::Pending {
            return Err(WorkflowError::InvalidState(format!(
                "Approval is {:?}, not pending",
                approval.status
            )));
        }

        if !approval.required_approvers.contains(&actor_id) {
            return Err(WorkflowError::NotAuthorized);
        }

        let tenant_id = approval.tenant_id;
        let run_id = approval.run_id;

        // Update approval
        approval.decided_at = Some(chrono::Utc::now());
        approval.decided_by = Some(actor_id);
        approval.decision = Some(request.decision);
        approval.decision_reason = request.reason.clone();
        approval.status = match request.decision {
            ApprovalDecision::Approve => ApprovalStatus::Approved,
            ApprovalDecision::Reject => ApprovalStatus::Rejected,
            ApprovalDecision::NeedsMoreInfo => ApprovalStatus::NeedsMoreInfo,
        };

        drop(approvals);

        // Update run status based on decision
        {
            let mut runs = self.runs.write().unwrap();
            if let Some(run) = runs.get_mut(&run_id) {
                match request.decision {
                    ApprovalDecision::Approve => {
                        run.status = WorkflowRunStatus::Running;
                    }
                    ApprovalDecision::Reject => {
                        run.status = WorkflowRunStatus::Failed;
                        run.completed_at = Some(chrono::Utc::now());
                        run.error = Some("Approval rejected".to_string());
                    }
                    ApprovalDecision::NeedsMoreInfo => {
                        run.status = WorkflowRunStatus::Paused;
                    }
                }
            }
        }

        // Audit the decision
        let action = match request.decision {
            ApprovalDecision::Approve => AuditAction::ApprovalGranted,
            ApprovalDecision::Reject | ApprovalDecision::NeedsMoreInfo => AuditAction::ApprovalDenied,
        };

        self.audit.record(
            tenant_id,
            actor_id,
            action,
            ObjectType::Approval,
            request.approval_id.to_string(),
            Some(serde_json::json!({
                "decision": format!("{:?}", request.decision),
                "reason": request.reason,
            })),
        );

        info!(
            approval_id = %request.approval_id,
            decision = ?request.decision,
            "Approval decision submitted"
        );

        Ok(())
    }

    /// Send an external event to a waiting workflow.
    pub fn send_event(&self, event: WorkflowEvent) -> Result<(), WorkflowError> {
        let mut runs = self.runs.write().unwrap();
        let run = runs
            .get_mut(&event.run_id)
            .ok_or(WorkflowError::NotFound)?;

        if run.status != WorkflowRunStatus::WaitingForEvent {
            return Err(WorkflowError::InvalidState(format!(
                "Run is {:?}, not waiting for event",
                run.status
            )));
        }

        // Store event in context
        if let Some(obj) = run.context.as_object_mut() {
            obj.insert(format!("event_{}", event.event_type), event.payload);
        }

        run.status = WorkflowRunStatus::Running;

        info!(run_id = %event.run_id, event_type = %event.event_type, "Event received");

        Ok(())
    }

    /// Cancel a workflow run.
    pub fn cancel_run(&self, run_id: WorkflowRunId, actor_id: UserId) -> Result<(), WorkflowError> {
        let mut runs = self.runs.write().unwrap();
        let run = runs.get_mut(&run_id).ok_or(WorkflowError::NotFound)?;

        if run.status == WorkflowRunStatus::Completed || run.status == WorkflowRunStatus::Failed {
            return Err(WorkflowError::InvalidState(format!(
                "Cannot cancel run in {:?} state",
                run.status
            )));
        }

        let tenant_id = run.tenant_id;
        run.status = WorkflowRunStatus::Cancelled;
        run.completed_at = Some(chrono::Utc::now());

        drop(runs);

        self.audit.record(
            tenant_id,
            actor_id,
            AuditAction::WorkflowRunFailed,
            ObjectType::WorkflowRun,
            run_id.to_string(),
            Some(serde_json::json!({"reason": "cancelled"})),
        );

        Ok(())
    }
}

/// Workflow service errors.
#[derive(Debug, thiserror::Error)]
pub enum WorkflowError {
    #[error("Workflow not found")]
    NotFound,

    #[error("Workflow is inactive")]
    Inactive,

    #[error("Approval not found")]
    ApprovalNotFound,

    #[error("Not authorized")]
    NotAuthorized,

    #[error("Invalid state: {0}")]
    InvalidState(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_workflow_request() -> CreateWorkflowRequest {
        CreateWorkflowRequest {
            name: "Test Workflow".to_string(),
            description: Some("A test workflow".to_string()),
            nodes: vec![
                WorkflowNode {
                    id: "start".to_string(),
                    node_type: NodeType::Start,
                    name: "Start".to_string(),
                    config: serde_json::json!({}),
                    required_permissions: vec![],
                    data_scope: None,
                    is_deterministic: true,
                    requires_approval: false,
                },
                WorkflowNode {
                    id: "approval".to_string(),
                    node_type: NodeType::Approval,
                    name: "Review".to_string(),
                    config: serde_json::json!({"title": "Please review"}),
                    required_permissions: vec![],
                    data_scope: None,
                    is_deterministic: false,
                    requires_approval: true,
                },
                WorkflowNode {
                    id: "end".to_string(),
                    node_type: NodeType::End,
                    name: "End".to_string(),
                    config: serde_json::json!({}),
                    required_permissions: vec![],
                    data_scope: None,
                    is_deterministic: true,
                    requires_approval: false,
                },
            ],
            edges: vec![
                WorkflowEdge {
                    from_node: "start".to_string(),
                    to_node: "approval".to_string(),
                    condition: None,
                },
                WorkflowEdge {
                    from_node: "approval".to_string(),
                    to_node: "end".to_string(),
                    condition: None,
                },
            ],
        }
    }

    #[test]
    fn test_workflow_lifecycle() {
        let audit = Arc::new(AuditService::new());
        let usage = Arc::new(UsageService::new());
        let service = WorkflowService::new(audit, usage);

        let tenant_id = TenantId::new();
        let actor_id = UserId::new();
        let case_id = CaseId::new();

        // Create workflow
        let workflow_id = service.create_workflow(
            tenant_id,
            actor_id,
            create_test_workflow_request(),
        );

        // Verify it exists
        let workflow = service.get_workflow(workflow_id).unwrap();
        assert_eq!(workflow.name, "Test Workflow");
        assert_eq!(workflow.nodes.len(), 3);

        // Trigger run
        let run_id = service
            .trigger_run(
                tenant_id,
                actor_id,
                TriggerWorkflowRequest {
                    workflow_id,
                    case_id,
                    initial_context: None,
                },
            )
            .unwrap();

        // Verify run exists
        let run = service.get_run(run_id).unwrap();
        assert_eq!(run.status, WorkflowRunStatus::Running);
    }

    #[test]
    fn test_approval_flow() {
        let audit = Arc::new(AuditService::new());
        let usage = Arc::new(UsageService::new());
        let service = WorkflowService::new(audit, usage);

        let tenant_id = TenantId::new();
        let actor_id = UserId::new();
        let approver_id = UserId::new();
        let case_id = CaseId::new();

        // Create and trigger workflow
        let workflow_id = service.create_workflow(
            tenant_id,
            actor_id,
            create_test_workflow_request(),
        );

        let run_id = service
            .trigger_run(
                tenant_id,
                actor_id,
                TriggerWorkflowRequest {
                    workflow_id,
                    case_id,
                    initial_context: None,
                },
            )
            .unwrap();

        // Create approval
        let approval_id = service.create_approval(
            run_id,
            ulid::Ulid::new(),
            tenant_id,
            case_id,
            "Review required".to_string(),
            serde_json::json!({}),
            vec![approver_id],
        );

        // Verify run is waiting
        let run = service.get_run(run_id).unwrap();
        assert_eq!(run.status, WorkflowRunStatus::WaitingForApproval);

        // Submit approval
        service
            .submit_approval(
                approver_id,
                SubmitApprovalRequest {
                    approval_id,
                    decision: ApprovalDecision::Approve,
                    reason: Some("Looks good".to_string()),
                },
            )
            .unwrap();

        // Verify run is running again
        let run = service.get_run(run_id).unwrap();
        assert_eq!(run.status, WorkflowRunStatus::Running);

        // Verify approval is approved
        let approval = service.get_approval(approval_id).unwrap();
        assert_eq!(approval.status, ApprovalStatus::Approved);
    }
}
