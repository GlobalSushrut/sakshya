//! Usage metering types for billing ($10-$100/user based on volume).
//!
//! Every billable action emits a usage event for pricing calculations.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::TenantId;

/// Unique identifier for a usage event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UsageEventId(pub Ulid);

impl UsageEventId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for UsageEventId {
    fn default() -> Self {
        Self::new()
    }
}

/// A usage event for metering and billing.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageEvent {
    pub id: UsageEventId,
    pub tenant_id: TenantId,
    pub meter: UsageMeter,
    pub quantity: f64,
    pub unit: UsageUnit,
    pub timestamp: DateTime<Utc>,
    pub tags: Vec<UsageTag>,
}

/// Types of metered usage (maps to pricing tiers).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageMeter {
    // Storage
    StorageBytes,
    EgressBytes,
    
    // Workers / Compute
    ComputeSeconds,
    GpuSeconds,
    OcrPages,
    TranscriptionMinutes,
    EmbeddingTokens,
    
    // AI / LLM
    LlmInputTokens,
    LlmOutputTokens,
    AgentToolCalls,
    AgentRunMinutes,
    
    // Workflows
    WorkflowExecutions,
    WorkflowSteps,
    ApprovalRequests,
    
    // Sharing / Collaboration
    ActiveSeats,
    ExternalShares,
    ExternalViews,
    
    // Evidence Memory
    IndexedBytes,
    QueryCount,
    
    // Custom meter for extensibility
    Custom(String),
}

/// Units for usage quantities.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UsageUnit {
    Bytes,
    Seconds,
    Minutes,
    Pages,
    Tokens,
    Count,
}

/// Tags for categorizing usage (for detailed billing breakdowns).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageTag {
    pub key: String,
    pub value: String,
}

impl UsageTag {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

/// Builder for creating usage events.
pub struct UsageEventBuilder {
    tenant_id: TenantId,
    meter: UsageMeter,
    quantity: f64,
    unit: UsageUnit,
    tags: Vec<UsageTag>,
}

impl UsageEventBuilder {
    pub fn new(tenant_id: TenantId, meter: UsageMeter, quantity: f64, unit: UsageUnit) -> Self {
        Self {
            tenant_id,
            meter,
            quantity,
            unit,
            tags: Vec::new(),
        }
    }

    pub fn tag(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.push(UsageTag::new(key, value));
        self
    }

    pub fn case_id(self, case_id: impl Into<String>) -> Self {
        self.tag("case_id", case_id)
    }

    pub fn job_id(self, job_id: impl Into<String>) -> Self {
        self.tag("job_id", job_id)
    }

    pub fn workflow_id(self, workflow_id: impl Into<String>) -> Self {
        self.tag("workflow_id", workflow_id)
    }

    pub fn agent_id(self, agent_id: impl Into<String>) -> Self {
        self.tag("agent_id", agent_id)
    }

    pub fn build(self) -> UsageEvent {
        UsageEvent {
            id: UsageEventId::new(),
            tenant_id: self.tenant_id,
            meter: self.meter,
            quantity: self.quantity,
            unit: self.unit,
            timestamp: Utc::now(),
            tags: self.tags,
        }
    }
}

/// Pricing tier limits (for enforcing plan boundaries).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanLimits {
    /// Maximum storage in bytes
    pub max_storage_bytes: u64,
    /// Maximum OCR pages per month
    pub max_ocr_pages_per_month: u32,
    /// Maximum LLM tokens per month
    pub max_llm_tokens_per_month: u64,
    /// Maximum external shares
    pub max_external_shares: u32,
    /// Maximum workflow executions per month
    pub max_workflow_executions_per_month: u32,
    /// Maximum agent runs per month
    pub max_agent_runs_per_month: u32,
    /// Whether SSO is enabled
    pub sso_enabled: bool,
    /// Whether SIEM export is enabled
    pub siem_export_enabled: bool,
    /// Data retention days
    pub retention_days: u32,
}

impl PlanLimits {
    /// Starter plan: $10-$20/user
    pub fn starter() -> Self {
        Self {
            max_storage_bytes: 10 * 1024 * 1024 * 1024, // 10 GB
            max_ocr_pages_per_month: 500,
            max_llm_tokens_per_month: 100_000,
            max_external_shares: 10,
            max_workflow_executions_per_month: 50,
            max_agent_runs_per_month: 20,
            sso_enabled: false,
            siem_export_enabled: false,
            retention_days: 90,
        }
    }

    /// Pro plan: $30-$60/user
    pub fn pro() -> Self {
        Self {
            max_storage_bytes: 100 * 1024 * 1024 * 1024, // 100 GB
            max_ocr_pages_per_month: 5_000,
            max_llm_tokens_per_month: 1_000_000,
            max_external_shares: 100,
            max_workflow_executions_per_month: 500,
            max_agent_runs_per_month: 200,
            sso_enabled: false,
            siem_export_enabled: false,
            retention_days: 365,
        }
    }

    /// Enterprise plan: $80-$100+/user
    pub fn enterprise() -> Self {
        Self {
            max_storage_bytes: u64::MAX, // Unlimited
            max_ocr_pages_per_month: u32::MAX,
            max_llm_tokens_per_month: u64::MAX,
            max_external_shares: u32::MAX,
            max_workflow_executions_per_month: u32::MAX,
            max_agent_runs_per_month: u32::MAX,
            sso_enabled: true,
            siem_export_enabled: true,
            retention_days: u32::MAX, // Unlimited
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_event_builder() {
        let tenant_id = TenantId::new();
        let event = UsageEventBuilder::new(
            tenant_id,
            UsageMeter::OcrPages,
            10.0,
            UsageUnit::Pages,
        )
        .case_id("case_123")
        .job_id("job_456")
        .build();

        assert_eq!(event.tenant_id, tenant_id);
        assert_eq!(event.meter, UsageMeter::OcrPages);
        assert_eq!(event.quantity, 10.0);
        assert_eq!(event.tags.len(), 2);
    }
}
