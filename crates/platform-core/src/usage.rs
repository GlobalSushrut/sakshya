//! Usage metering service for billing ($10-$100/user based on volume).

use chrono::Datelike;
use platform_types::{
    PlanLimits, PricingPlan, TenantId, UsageEvent, UsageEventBuilder, UsageEventId,
    UsageMeter, UsageUnit,
};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tracing::{info, warn, instrument};

/// Service for recording and querying usage events.
pub struct UsageService {
    /// In-memory store for development; replace with Postgres in production.
    events: Arc<RwLock<Vec<UsageEvent>>>,
    /// Cached plan limits per tenant.
    plan_limits: Arc<RwLock<HashMap<TenantId, PlanLimits>>>,
}

impl UsageService {
    pub fn new() -> Self {
        Self {
            events: Arc::new(RwLock::new(Vec::new())),
            plan_limits: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Set the plan limits for a tenant.
    pub fn set_plan(&self, tenant_id: TenantId, plan: PricingPlan) {
        let limits = match plan {
            PricingPlan::Starter => PlanLimits::starter(),
            PricingPlan::Pro => PlanLimits::pro(),
            PricingPlan::Enterprise => PlanLimits::enterprise(),
        };
        let mut plans = self.plan_limits.write().unwrap();
        plans.insert(tenant_id, limits);
    }

    /// Record a usage event.
    #[instrument(skip(self), fields(meter = ?meter))]
    pub fn record(
        &self,
        tenant_id: TenantId,
        meter: UsageMeter,
        quantity: f64,
        unit: UsageUnit,
    ) -> UsageEventId {
        let event = UsageEventBuilder::new(tenant_id, meter.clone(), quantity, unit).build();
        let event_id = event.id;

        {
            let mut events = self.events.write().unwrap();
            events.push(event);
        }

        info!(
            event_id = ?event_id,
            quantity = quantity,
            "Usage event recorded"
        );

        event_id
    }

    /// Record usage with tags for detailed tracking.
    pub fn record_with_tags(
        &self,
        tenant_id: TenantId,
        meter: UsageMeter,
        quantity: f64,
        unit: UsageUnit,
        tags: Vec<(String, String)>,
    ) -> UsageEventId {
        let mut builder = UsageEventBuilder::new(tenant_id, meter, quantity, unit);
        for (key, value) in tags {
            builder = builder.tag(key, value);
        }
        let event = builder.build();
        let event_id = event.id;

        {
            let mut events = self.events.write().unwrap();
            events.push(event);
        }

        event_id
    }

    /// Check if a usage action is within plan limits.
    pub fn check_limit(
        &self,
        tenant_id: TenantId,
        meter: &UsageMeter,
        additional_quantity: f64,
    ) -> LimitCheckResult {
        let limits = {
            let plans = self.plan_limits.read().unwrap();
            plans.get(&tenant_id).cloned().unwrap_or_else(PlanLimits::starter)
        };

        let current_usage = self.get_monthly_usage(tenant_id, meter);
        let projected = current_usage + additional_quantity;

        let limit = match meter {
            UsageMeter::StorageBytes => limits.max_storage_bytes as f64,
            UsageMeter::OcrPages => limits.max_ocr_pages_per_month as f64,
            UsageMeter::LlmInputTokens | UsageMeter::LlmOutputTokens => {
                limits.max_llm_tokens_per_month as f64
            }
            UsageMeter::ExternalShares => limits.max_external_shares as f64,
            UsageMeter::WorkflowExecutions => limits.max_workflow_executions_per_month as f64,
            UsageMeter::AgentRunMinutes => limits.max_agent_runs_per_month as f64,
            _ => f64::MAX, // No limit for other meters
        };

        if projected > limit {
            warn!(
                tenant_id = %tenant_id,
                meter = ?meter,
                current = current_usage,
                additional = additional_quantity,
                limit = limit,
                "Plan limit would be exceeded"
            );
            LimitCheckResult::Exceeded {
                current: current_usage,
                limit,
                requested: additional_quantity,
            }
        } else {
            LimitCheckResult::Allowed {
                current: current_usage,
                limit,
                remaining: limit - projected,
            }
        }
    }

    /// Get monthly usage for a specific meter.
    pub fn get_monthly_usage(&self, tenant_id: TenantId, meter: &UsageMeter) -> f64 {
        let now = chrono::Utc::now();
        let month_start = now
            .date_naive()
            .with_day(1)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap()
            .and_utc();

        let events = self.events.read().unwrap();
        events
            .iter()
            .filter(|e| e.tenant_id == tenant_id)
            .filter(|e| &e.meter == meter)
            .filter(|e| e.timestamp >= month_start)
            .map(|e| e.quantity)
            .sum()
    }

    /// Get usage summary for billing.
    pub fn get_billing_summary(&self, tenant_id: TenantId) -> BillingSummary {
        let events = self.events.read().unwrap();
        let tenant_events: Vec<_> = events
            .iter()
            .filter(|e| e.tenant_id == tenant_id)
            .collect();

        let mut by_meter: HashMap<String, f64> = HashMap::new();
        for event in &tenant_events {
            let key = format!("{:?}", event.meter);
            *by_meter.entry(key).or_default() += event.quantity;
        }

        BillingSummary {
            tenant_id,
            total_events: tenant_events.len(),
            usage_by_meter: by_meter,
        }
    }

    /// Roll up daily usage for billing (background job).
    pub fn rollup_daily(&self, tenant_id: TenantId) -> DailyRollup {
        let today = chrono::Utc::now().date_naive();
        let day_start = today.and_hms_opt(0, 0, 0).unwrap().and_utc();
        let day_end = today.and_hms_opt(23, 59, 59).unwrap().and_utc();

        let events = self.events.read().unwrap();
        let day_events: Vec<_> = events
            .iter()
            .filter(|e| e.tenant_id == tenant_id)
            .filter(|e| e.timestamp >= day_start && e.timestamp <= day_end)
            .collect();

        let mut by_meter: HashMap<String, f64> = HashMap::new();
        for event in &day_events {
            let key = format!("{:?}", event.meter);
            *by_meter.entry(key).or_default() += event.quantity;
        }

        DailyRollup {
            tenant_id,
            date: today,
            usage_by_meter: by_meter,
        }
    }
}

impl Default for UsageService {
    fn default() -> Self {
        Self::new()
    }
}

/// Result of a limit check.
#[derive(Debug, Clone)]
pub enum LimitCheckResult {
    Allowed {
        current: f64,
        limit: f64,
        remaining: f64,
    },
    Exceeded {
        current: f64,
        limit: f64,
        requested: f64,
    },
}

impl LimitCheckResult {
    pub fn is_allowed(&self) -> bool {
        matches!(self, Self::Allowed { .. })
    }
}

/// Billing summary for a tenant.
#[derive(Debug, Clone)]
pub struct BillingSummary {
    pub tenant_id: TenantId,
    pub total_events: usize,
    pub usage_by_meter: HashMap<String, f64>,
}

/// Daily usage rollup for billing.
#[derive(Debug, Clone)]
pub struct DailyRollup {
    pub tenant_id: TenantId,
    pub date: chrono::NaiveDate,
    pub usage_by_meter: HashMap<String, f64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usage_recording() {
        let service = UsageService::new();
        let tenant_id = TenantId::new();

        service.record(tenant_id, UsageMeter::OcrPages, 10.0, UsageUnit::Pages);
        service.record(tenant_id, UsageMeter::OcrPages, 5.0, UsageUnit::Pages);

        let usage = service.get_monthly_usage(tenant_id, &UsageMeter::OcrPages);
        assert_eq!(usage, 15.0);
    }

    #[test]
    fn test_limit_checking() {
        let service = UsageService::new();
        let tenant_id = TenantId::new();

        // Set starter plan (500 OCR pages/month)
        service.set_plan(tenant_id, PricingPlan::Starter);

        // Record some usage
        service.record(tenant_id, UsageMeter::OcrPages, 400.0, UsageUnit::Pages);

        // Check if we can do 50 more (should be allowed)
        let result = service.check_limit(tenant_id, &UsageMeter::OcrPages, 50.0);
        assert!(result.is_allowed());

        // Check if we can do 200 more (should be exceeded)
        let result = service.check_limit(tenant_id, &UsageMeter::OcrPages, 200.0);
        assert!(!result.is_allowed());
    }
}
