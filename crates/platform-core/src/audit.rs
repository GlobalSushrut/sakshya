//! Audit logging service with append-only, hash-chained events.
//!
//! Mirrors the kernel's event log pattern for cloud-side traceability.

use platform_types::{
    AuditAction, AuditEvent, AuditEventBuilder, AuditEventId, ObjectType, TenantId, UserId,
};
use std::sync::{Arc, RwLock};
use tracing::{info, instrument};

/// Service for recording and querying audit events.
pub struct AuditService {
    /// In-memory store for development; replace with Postgres in production.
    events: Arc<RwLock<Vec<AuditEvent>>>,
    /// Last hash in the chain.
    last_hash: Arc<RwLock<String>>,
}

impl AuditService {
    /// Create a new audit service with genesis hash.
    pub fn new() -> Self {
        Self {
            events: Arc::new(RwLock::new(Vec::new())),
            last_hash: Arc::new(RwLock::new("genesis".to_string())),
        }
    }

    /// Record an audit event with proper hash chaining.
    #[instrument(skip(self, payload, object_ref), fields(action = ?action, object_type = ?object_type))]
    pub fn record(
        &self,
        tenant_id: TenantId,
        actor_id: UserId,
        action: AuditAction,
        object_type: ObjectType,
        object_ref: impl Into<String>,
        payload: Option<serde_json::Value>,
    ) -> AuditEventId {
        let object_ref = object_ref.into();
        
        let prev_hash = {
            let hash = self.last_hash.read().unwrap();
            hash.clone()
        };

        let mut builder = AuditEventBuilder::new(
            tenant_id,
            actor_id,
            action.clone(),
            object_type.clone(),
            &object_ref,
        );

        if let Some(p) = payload {
            builder = builder.payload(p);
        }

        let event = builder.build(&prev_hash);
        let event_id = event.id;
        let new_hash = event.event_hash.clone();

        // Update chain
        {
            let mut hash = self.last_hash.write().unwrap();
            *hash = new_hash;
        }

        // Store event
        {
            let mut events = self.events.write().unwrap();
            events.push(event);
        }

        info!(
            event_id = %event_id,
            "Audit event recorded"
        );

        event_id
    }

    /// Query audit events for a tenant.
    pub fn query(
        &self,
        tenant_id: TenantId,
        filter: AuditQueryFilter,
    ) -> Vec<AuditEvent> {
        let events = self.events.read().unwrap();
        events
            .iter()
            .filter(|e| e.tenant_id == tenant_id)
            .filter(|e| {
                if let Some(ref action) = filter.action {
                    &e.action == action
                } else {
                    true
                }
            })
            .filter(|e| {
                if let Some(ref object_type) = filter.object_type {
                    &e.object_type == object_type
                } else {
                    true
                }
            })
            .filter(|e| {
                if let Some(ref actor_id) = filter.actor_id {
                    &e.actor_id == actor_id
                } else {
                    true
                }
            })
            .filter(|e| {
                if let Some(ref since) = filter.since {
                    &e.timestamp >= since
                } else {
                    true
                }
            })
            .filter(|e| {
                if let Some(ref until) = filter.until {
                    &e.timestamp <= until
                } else {
                    true
                }
            })
            .take(filter.limit.unwrap_or(100) as usize)
            .cloned()
            .collect()
    }

    /// Verify the integrity of the audit chain.
    pub fn verify_chain(&self, tenant_id: TenantId) -> ChainVerificationResult {
        let events = self.events.read().unwrap();
        let tenant_events: Vec<_> = events
            .iter()
            .filter(|e| e.tenant_id == tenant_id)
            .collect();

        if tenant_events.is_empty() {
            return ChainVerificationResult {
                valid: true,
                event_count: 0,
                first_event_id: None,
                last_event_id: None,
                broken_at: None,
            };
        }

        let mut prev_hash = "genesis".to_string();
        let mut broken_at = None;

        for event in &tenant_events {
            if event.prev_hash != prev_hash {
                broken_at = Some(event.id);
                break;
            }
            prev_hash = event.event_hash.clone();
        }

        ChainVerificationResult {
            valid: broken_at.is_none(),
            event_count: tenant_events.len(),
            first_event_id: tenant_events.first().map(|e| e.id),
            last_event_id: tenant_events.last().map(|e| e.id),
            broken_at,
        }
    }

    /// Export audit events for SIEM integration (enterprise feature).
    pub fn export_for_siem(
        &self,
        tenant_id: TenantId,
        format: SiemExportFormat,
    ) -> String {
        let events = self.query(tenant_id, AuditQueryFilter::default());
        
        match format {
            SiemExportFormat::JsonLines => {
                events
                    .iter()
                    .map(|e| serde_json::to_string(e).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            SiemExportFormat::Csv => {
                let mut csv = "id,tenant_id,actor_id,action,object_type,object_ref,timestamp,event_hash\n".to_string();
                for e in events {
                    csv.push_str(&format!(
                        "{},{},{},{:?},{:?},{},{},{}\n",
                        e.id, e.tenant_id, e.actor_id, e.action, e.object_type,
                        e.object_ref, e.timestamp.to_rfc3339(), e.event_hash
                    ));
                }
                csv
            }
        }
    }
}

impl Default for AuditService {
    fn default() -> Self {
        Self::new()
    }
}

/// Filter for querying audit events.
#[derive(Debug, Default, Clone)]
pub struct AuditQueryFilter {
    pub action: Option<AuditAction>,
    pub object_type: Option<ObjectType>,
    pub actor_id: Option<UserId>,
    pub since: Option<chrono::DateTime<chrono::Utc>>,
    pub until: Option<chrono::DateTime<chrono::Utc>>,
    pub limit: Option<u32>,
}

/// Result of chain verification.
#[derive(Debug, Clone)]
pub struct ChainVerificationResult {
    pub valid: bool,
    pub event_count: usize,
    pub first_event_id: Option<AuditEventId>,
    pub last_event_id: Option<AuditEventId>,
    pub broken_at: Option<AuditEventId>,
}

/// Export formats for SIEM integration.
#[derive(Debug, Clone, Copy)]
pub enum SiemExportFormat {
    JsonLines,
    Csv,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_chain_integrity() {
        let service = AuditService::new();
        let tenant_id = TenantId::new();
        let user_id = UserId::new();

        // Record some events
        service.record(
            tenant_id,
            user_id,
            AuditAction::UserLogin,
            ObjectType::User,
            user_id.to_string(),
            None,
        );

        service.record(
            tenant_id,
            user_id,
            AuditAction::CaseCreated,
            ObjectType::Case,
            "case_123",
            Some(serde_json::json!({"name": "Test Case"})),
        );

        service.record(
            tenant_id,
            user_id,
            AuditAction::CaseViewed,
            ObjectType::Case,
            "case_123",
            None,
        );

        // Verify chain
        let result = service.verify_chain(tenant_id);
        assert!(result.valid);
        assert_eq!(result.event_count, 3);
        assert!(result.broken_at.is_none());
    }

    #[test]
    fn test_audit_query() {
        let service = AuditService::new();
        let tenant_id = TenantId::new();
        let user_id = UserId::new();

        service.record(
            tenant_id,
            user_id,
            AuditAction::CaseCreated,
            ObjectType::Case,
            "case_1",
            None,
        );

        service.record(
            tenant_id,
            user_id,
            AuditAction::CaseViewed,
            ObjectType::Case,
            "case_1",
            None,
        );

        // Query all
        let all = service.query(tenant_id, AuditQueryFilter::default());
        assert_eq!(all.len(), 2);

        // Query by action
        let created = service.query(
            tenant_id,
            AuditQueryFilter {
                action: Some(AuditAction::CaseCreated),
                ..Default::default()
            },
        );
        assert_eq!(created.len(), 1);
    }
}
