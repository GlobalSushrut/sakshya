//! Append-only audit log types for cloud-side traceability.
//!
//! Every privileged action writes an audit event with hash chaining,
//! matching the kernel's append-only event log pattern.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::{TenantId, UserId};

/// Unique identifier for an audit event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct AuditEventId(pub Ulid);

impl AuditEventId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for AuditEventId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for AuditEventId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// An immutable audit event in the cloud audit log.
///
/// Hash-chained for tamper evidence, similar to the kernel's event log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEvent {
    pub id: AuditEventId,
    pub tenant_id: TenantId,
    pub actor_id: UserId,
    pub action: AuditAction,
    pub object_type: ObjectType,
    pub object_ref: String,
    pub timestamp: DateTime<Utc>,
    pub prev_hash: String,
    pub event_hash: String,
    pub payload: serde_json::Value,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

/// Categories of auditable actions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    // Tenant/User management
    TenantCreated,
    TenantUpdated,
    TenantDeleted,
    UserCreated,
    UserInvited,
    UserUpdated,
    UserDeleted,
    UserLogin,
    UserLogout,
    
    // Case operations
    CaseCreated,
    CaseImported,
    CaseViewed,
    CaseShared,
    CaseUnshared,
    
    // Evidence operations
    ObjectViewed,
    ObjectDownloaded,
    
    // Comments
    CommentCreated,
    CommentDeleted,
    
    // Jobs/Workers
    JobSubmitted,
    JobCompleted,
    JobFailed,
    JobCancelled,
    
    // Workflows
    WorkflowCreated,
    WorkflowUpdated,
    WorkflowDeleted,
    WorkflowRunStarted,
    WorkflowRunCompleted,
    WorkflowRunFailed,
    ApprovalRequested,
    ApprovalGranted,
    ApprovalDenied,
    
    // AI Agents
    AgentRunStarted,
    AgentRunCompleted,
    AgentRunFailed,
    AgentToolCalled,
    AgentFeedbackProvided,
    
    // Evidence Memory
    IndexCreated,
    IndexIngested,
    QueryExecuted,
    
    // Sharing
    ShareLinkCreated,
    ShareLinkAccessed,
    ShareLinkRevoked,
    
    // Admin
    PermissionGranted,
    PermissionRevoked,
    SettingsUpdated,
    
    // Custom action for extensibility
    Custom(String),
}

/// Types of objects that can be audited.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjectType {
    Tenant,
    User,
    Case,
    Object,
    Event,
    Comment,
    ShareLink,
    Job,
    Artifact,
    Workflow,
    WorkflowRun,
    Approval,
    AgentRun,
    Index,
    Query,
    Permission,
    Settings,
}

/// Builder for creating audit events with proper hash chaining.
pub struct AuditEventBuilder {
    tenant_id: TenantId,
    actor_id: UserId,
    action: AuditAction,
    object_type: ObjectType,
    object_ref: String,
    payload: serde_json::Value,
    ip_address: Option<String>,
    user_agent: Option<String>,
}

impl AuditEventBuilder {
    pub fn new(
        tenant_id: TenantId,
        actor_id: UserId,
        action: AuditAction,
        object_type: ObjectType,
        object_ref: impl Into<String>,
    ) -> Self {
        Self {
            tenant_id,
            actor_id,
            action,
            object_type,
            object_ref: object_ref.into(),
            payload: serde_json::Value::Null,
            ip_address: None,
            user_agent: None,
        }
    }

    pub fn payload(mut self, payload: serde_json::Value) -> Self {
        self.payload = payload;
        self
    }

    pub fn ip_address(mut self, ip: impl Into<String>) -> Self {
        self.ip_address = Some(ip.into());
        self
    }

    pub fn user_agent(mut self, ua: impl Into<String>) -> Self {
        self.user_agent = Some(ua.into());
        self
    }

    /// Build the audit event with hash chaining.
    pub fn build(self, prev_hash: &str) -> AuditEvent {
        let id = AuditEventId::new();
        let timestamp = Utc::now();

        // Compute event hash using BLAKE3 (same pattern as kernel)
        let hash_input = format!(
            "{}|{}|{}|{:?}|{:?}|{}|{}|{}",
            id,
            self.tenant_id,
            self.actor_id,
            self.action,
            self.object_type,
            self.object_ref,
            timestamp.to_rfc3339(),
            prev_hash
        );
        let event_hash = blake3::hash(hash_input.as_bytes()).to_hex().to_string();

        AuditEvent {
            id,
            tenant_id: self.tenant_id,
            actor_id: self.actor_id,
            action: self.action,
            object_type: self.object_type,
            object_ref: self.object_ref,
            timestamp,
            prev_hash: prev_hash.to_string(),
            event_hash,
            payload: self.payload,
            ip_address: self.ip_address,
            user_agent: self.user_agent,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audit_event_hash_chain() {
        let tenant_id = TenantId::new();
        let user_id = UserId::new();

        let event1 = AuditEventBuilder::new(
            tenant_id,
            user_id,
            AuditAction::UserLogin,
            ObjectType::User,
            user_id.to_string(),
        )
        .build("genesis");

        let event2 = AuditEventBuilder::new(
            tenant_id,
            user_id,
            AuditAction::CaseCreated,
            ObjectType::Case,
            "case_123",
        )
        .build(&event1.event_hash);

        assert_eq!(event2.prev_hash, event1.event_hash);
        assert_ne!(event1.event_hash, event2.event_hash);
    }
}
