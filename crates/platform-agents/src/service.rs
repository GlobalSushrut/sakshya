//! Agent service for managing AI agent runs.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tracing::{info, warn, instrument};

use platform_core::{AuditService, UsageService};
use platform_memory::{Citation, MemoryService};
use platform_types::{AuditAction, ObjectType, TenantId, UsageMeter, UsageUnit, UserId};

use crate::{
    AgentFeedback, AgentResponse, AgentRun, AgentRunId, AgentRunStatus, AgentType,
    FeedbackType, ModelInfo, ProvideFeedbackRequest, StartAgentRequest, TokenBudget,
    TokenUsage, ToolCallRecord, ToolCallStatus, ToolRegistry, TraceBuilder,
};
use sakshya_types::CaseId;

/// Service for managing AI agent runs.
pub struct AgentService {
    runs: Arc<RwLock<HashMap<AgentRunId, AgentRun>>>,
    feedback: Arc<RwLock<Vec<AgentFeedback>>>,
    tool_registry: Arc<ToolRegistry>,
    audit: Arc<AuditService>,
    usage: Arc<UsageService>,
}

impl AgentService {
    pub fn new(audit: Arc<AuditService>, usage: Arc<UsageService>) -> Self {
        Self {
            runs: Arc::new(RwLock::new(HashMap::new())),
            feedback: Arc::new(RwLock::new(Vec::new())),
            tool_registry: Arc::new(ToolRegistry::new()),
            audit,
            usage,
        }
    }

    /// Start a new agent run.
    #[instrument(skip(self, request), fields(agent_type = ?request.agent_type))]
    pub fn start_run(
        &self,
        tenant_id: TenantId,
        actor_id: UserId,
        request: StartAgentRequest,
    ) -> AgentRunId {
        let run_id = AgentRunId::new();
        let budget = request.budget.unwrap_or_default();

        let system_prompt = request.system_prompt.unwrap_or_else(|| {
            get_default_system_prompt(&request.agent_type)
        });

        let run = AgentRun {
            id: run_id,
            tenant_id,
            case_id: request.case_id,
            workflow_run_id: request.workflow_run_id,
            agent_type: request.agent_type.clone(),
            status: AgentRunStatus::Running,
            started_at: chrono::Utc::now(),
            completed_at: None,
            model_id: request.model_id.clone(),
            system_prompt: system_prompt.clone(),
            user_prompt: request.user_prompt.clone(),
            response: None,
            error: None,
            token_usage: TokenUsage::default(),
            budget,
        };

        {
            let mut runs = self.runs.write().unwrap();
            runs.insert(run_id, run);
        }

        // Record usage
        self.usage.record(
            tenant_id,
            UsageMeter::AgentRunMinutes,
            1.0,
            UsageUnit::Count,
        );

        self.audit.record(
            tenant_id,
            actor_id,
            AuditAction::AgentRunStarted,
            ObjectType::AgentRun,
            run_id.to_string(),
            Some(serde_json::json!({
                "agent_type": format!("{:?}", request.agent_type),
                "model_id": request.model_id,
                "case_id": request.case_id.to_string(),
            })),
        );

        info!(run_id = %run_id, "Agent run started");

        run_id
    }

    /// Get an agent run.
    pub fn get_run(&self, run_id: AgentRunId) -> Option<AgentRun> {
        let runs = self.runs.read().unwrap();
        runs.get(&run_id).cloned()
    }

    /// List runs for a case.
    pub fn list_runs(&self, tenant_id: TenantId, case_id: CaseId) -> Vec<AgentRun> {
        let runs = self.runs.read().unwrap();
        runs.values()
            .filter(|r| r.tenant_id == tenant_id && r.case_id == case_id)
            .cloned()
            .collect()
    }

    /// Update token usage for a run.
    pub fn update_token_usage(
        &self,
        run_id: AgentRunId,
        input_tokens: u64,
        output_tokens: u64,
    ) -> Result<(), AgentError> {
        let mut runs = self.runs.write().unwrap();
        let run = runs.get_mut(&run_id).ok_or(AgentError::NotFound)?;

        run.token_usage.add(input_tokens, output_tokens);

        // Check budget
        if run.budget.is_exceeded(&run.token_usage, 0) {
            run.status = AgentRunStatus::BudgetExceeded;
            run.completed_at = Some(chrono::Utc::now());
            run.error = Some("Token budget exceeded".to_string());
            warn!(run_id = %run_id, "Agent run budget exceeded");
        }

        // Record usage
        let tenant_id = run.tenant_id;
        drop(runs);

        self.usage.record(
            tenant_id,
            UsageMeter::LlmInputTokens,
            input_tokens as f64,
            UsageUnit::Tokens,
        );

        self.usage.record(
            tenant_id,
            UsageMeter::LlmOutputTokens,
            output_tokens as f64,
            UsageUnit::Tokens,
        );

        Ok(())
    }

    /// Record a tool call.
    pub fn record_tool_call(
        &self,
        run_id: AgentRunId,
        actor_id: UserId,
        tool_name: &str,
        inputs: serde_json::Value,
    ) -> Result<ulid::Ulid, AgentError> {
        let mut runs = self.runs.write().unwrap();
        let run = runs.get_mut(&run_id).ok_or(AgentError::NotFound)?;

        let tool = self.tool_registry.get(tool_name);
        let requires_approval = tool.map(|t| t.requires_approval).unwrap_or(true);

        let tool_call_id = ulid::Ulid::new();
        let tenant_id = run.tenant_id;

        drop(runs);

        // Record usage
        self.usage.record(
            tenant_id,
            UsageMeter::AgentToolCalls,
            1.0,
            UsageUnit::Count,
        );

        self.audit.record(
            tenant_id,
            actor_id,
            AuditAction::AgentToolCalled,
            ObjectType::AgentRun,
            run_id.to_string(),
            Some(serde_json::json!({
                "tool_name": tool_name,
                "inputs": inputs,
                "requires_approval": requires_approval,
            })),
        );

        Ok(tool_call_id)
    }

    /// Complete an agent run with response.
    #[instrument(skip(self, response))]
    pub fn complete_run(
        &self,
        run_id: AgentRunId,
        response: AgentResponse,
    ) -> Result<(), AgentError> {
        let mut runs = self.runs.write().unwrap();
        let run = runs.get_mut(&run_id).ok_or(AgentError::NotFound)?;

        if run.status != AgentRunStatus::Running {
            return Err(AgentError::InvalidState(format!(
                "Cannot complete run in {:?} state",
                run.status
            )));
        }

        let tenant_id = run.tenant_id;
        run.status = AgentRunStatus::Completed;
        run.completed_at = Some(chrono::Utc::now());
        run.response = Some(response);

        drop(runs);

        self.audit.record(
            tenant_id,
            UserId::new(), // Would get from context
            AuditAction::AgentRunCompleted,
            ObjectType::AgentRun,
            run_id.to_string(),
            None,
        );

        info!(run_id = %run_id, "Agent run completed");

        Ok(())
    }

    /// Fail an agent run.
    pub fn fail_run(&self, run_id: AgentRunId, error: String) -> Result<(), AgentError> {
        let mut runs = self.runs.write().unwrap();
        let run = runs.get_mut(&run_id).ok_or(AgentError::NotFound)?;

        run.status = AgentRunStatus::Failed;
        run.completed_at = Some(chrono::Utc::now());
        run.error = Some(error.clone());

        let tenant_id = run.tenant_id;
        drop(runs);

        self.audit.record(
            tenant_id,
            UserId::new(),
            AuditAction::AgentRunFailed,
            ObjectType::AgentRun,
            run_id.to_string(),
            Some(serde_json::json!({"error": error})),
        );

        warn!(run_id = %run_id, error = %error, "Agent run failed");

        Ok(())
    }

    /// Provide feedback on an agent run.
    #[instrument(skip(self, request))]
    pub fn provide_feedback(
        &self,
        actor_id: UserId,
        request: ProvideFeedbackRequest,
    ) -> Result<ulid::Ulid, AgentError> {
        // Verify run exists
        let run = {
            let runs = self.runs.read().unwrap();
            runs.get(&request.run_id).cloned()
        };

        let run = run.ok_or(AgentError::NotFound)?;

        let feedback_id = ulid::Ulid::new();
        let feedback = AgentFeedback {
            id: feedback_id,
            run_id: request.run_id,
            feedback_type: request.feedback_type.clone(),
            rating: request.rating,
            comment: request.comment.clone(),
            provided_by: actor_id,
            provided_at: chrono::Utc::now(),
        };

        {
            let mut fb = self.feedback.write().unwrap();
            fb.push(feedback);
        }

        self.audit.record(
            run.tenant_id,
            actor_id,
            AuditAction::AgentFeedbackProvided,
            ObjectType::AgentRun,
            request.run_id.to_string(),
            Some(serde_json::json!({
                "feedback_type": format!("{:?}", request.feedback_type),
                "rating": request.rating,
            })),
        );

        info!(
            run_id = %request.run_id,
            feedback_id = %feedback_id,
            "Feedback provided"
        );

        Ok(feedback_id)
    }

    /// Get feedback for a run.
    pub fn get_feedback(&self, run_id: AgentRunId) -> Vec<AgentFeedback> {
        let fb = self.feedback.read().unwrap();
        fb.iter()
            .filter(|f| f.run_id == run_id)
            .cloned()
            .collect()
    }

    /// Get the tool registry.
    pub fn tool_registry(&self) -> &ToolRegistry {
        &self.tool_registry
    }
}

/// Get default system prompt for an agent type.
fn get_default_system_prompt(agent_type: &AgentType) -> String {
    match agent_type {
        AgentType::Summarizer => {
            "You are an expert summarizer for legal and investigative cases. \
             Provide concise, accurate summaries. Always cite your sources using \
             the evidence provided. Never make claims without citations."
                .to_string()
        }
        AgentType::QA => {
            "You are a question-answering assistant for case analysis. \
             Answer questions based only on the evidence provided. \
             Always cite specific documents, events, or objects that support your answer. \
             If you cannot find evidence to support an answer, say so clearly."
                .to_string()
        }
        AgentType::Extractor => {
            "You are an entity extraction specialist. \
             Extract entities (people, organizations, dates, amounts, locations) \
             from the provided evidence. For each entity, provide the exact citation \
             showing where it was found."
                .to_string()
        }
        AgentType::TimelineAnalyzer => {
            "You are a timeline analysis expert. \
             Analyze events chronologically and identify patterns, gaps, or anomalies. \
             Every event in your timeline must cite the source evidence."
                .to_string()
        }
        AgentType::DocumentReviewer => {
            "You are a document review specialist. \
             Review documents for relevance, privilege, and key information. \
             Provide detailed assessments with citations to specific sections."
                .to_string()
        }
        AgentType::Custom(_) => {
            "You are an AI assistant for case analysis. \
             Always base your responses on the evidence provided and cite your sources."
                .to_string()
        }
    }
}

/// Agent service errors.
#[derive(Debug, thiserror::Error)]
pub enum AgentError {
    #[error("Agent run not found")]
    NotFound,

    #[error("Invalid state: {0}")]
    InvalidState(String),

    #[error("Tool not allowed: {0}")]
    ToolNotAllowed(String),

    #[error("Budget exceeded")]
    BudgetExceeded,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_agent_lifecycle() {
        let audit = Arc::new(AuditService::new());
        let usage = Arc::new(UsageService::new());
        let service = AgentService::new(audit, usage);

        let tenant_id = TenantId::new();
        let actor_id = UserId::new();
        let case_id = CaseId::new();

        // Start run
        let run_id = service.start_run(
            tenant_id,
            actor_id,
            StartAgentRequest {
                case_id,
                agent_type: AgentType::QA,
                model_id: "gpt-4".to_string(),
                system_prompt: None,
                user_prompt: "What is in the contract?".to_string(),
                workflow_run_id: None,
                budget: None,
                allowed_tools: None,
                denied_tools: None,
            },
        );

        // Verify run exists
        let run = service.get_run(run_id).unwrap();
        assert_eq!(run.status, AgentRunStatus::Running);

        // Update token usage
        service.update_token_usage(run_id, 500, 200).unwrap();
        let run = service.get_run(run_id).unwrap();
        assert_eq!(run.token_usage.total_tokens, 700);

        // Complete run
        service
            .complete_run(
                run_id,
                AgentResponse {
                    content: "The contract contains...".to_string(),
                    citations: vec![],
                    tool_calls: vec![],
                    reasoning_trace: None,
                },
            )
            .unwrap();

        let run = service.get_run(run_id).unwrap();
        assert_eq!(run.status, AgentRunStatus::Completed);
    }

    #[test]
    fn test_budget_exceeded() {
        let audit = Arc::new(AuditService::new());
        let usage = Arc::new(UsageService::new());
        let service = AgentService::new(audit, usage);

        let tenant_id = TenantId::new();
        let actor_id = UserId::new();
        let case_id = CaseId::new();

        // Start run with small budget
        let run_id = service.start_run(
            tenant_id,
            actor_id,
            StartAgentRequest {
                case_id,
                agent_type: AgentType::QA,
                model_id: "gpt-4".to_string(),
                system_prompt: None,
                user_prompt: "Test".to_string(),
                workflow_run_id: None,
                budget: Some(TokenBudget {
                    max_input_tokens: 100,
                    max_output_tokens: 50,
                    max_total_tokens: 150,
                    max_tool_calls: 5,
                }),
                allowed_tools: None,
                denied_tools: None,
            },
        );

        // Exceed budget
        service.update_token_usage(run_id, 200, 100).unwrap();

        let run = service.get_run(run_id).unwrap();
        assert_eq!(run.status, AgentRunStatus::BudgetExceeded);
    }

    #[test]
    fn test_feedback() {
        let audit = Arc::new(AuditService::new());
        let usage = Arc::new(UsageService::new());
        let service = AgentService::new(audit, usage);

        let tenant_id = TenantId::new();
        let actor_id = UserId::new();
        let case_id = CaseId::new();

        let run_id = service.start_run(
            tenant_id,
            actor_id,
            StartAgentRequest {
                case_id,
                agent_type: AgentType::QA,
                model_id: "gpt-4".to_string(),
                system_prompt: None,
                user_prompt: "Test".to_string(),
                workflow_run_id: None,
                budget: None,
                allowed_tools: None,
                denied_tools: None,
            },
        );

        // Provide feedback
        service
            .provide_feedback(
                actor_id,
                ProvideFeedbackRequest {
                    run_id,
                    feedback_type: FeedbackType::Quality,
                    rating: Some(5),
                    comment: Some("Great response!".to_string()),
                },
            )
            .unwrap();

        let feedback = service.get_feedback(run_id);
        assert_eq!(feedback.len(), 1);
        assert_eq!(feedback[0].rating, Some(5));
    }
}
