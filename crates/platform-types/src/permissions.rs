//! Permission types for case-level access control.
//!
//! Implements "Canva-like" sharing: view / comment / edit permissions per case.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::{TenantId, UserId};
use sakshya_types::CaseId;

/// Unique identifier for a permission grant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PermissionId(pub Ulid);

impl PermissionId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for PermissionId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for PermissionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Case-level permission for a user.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CasePermission {
    pub id: PermissionId,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub user_id: UserId,
    pub level: PermissionLevel,
    pub granted_by: UserId,
    pub granted_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
}

/// Permission levels (Canva-like).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionLevel {
    /// Can view case timeline, objects, and snapshots
    View,
    /// Can view + add comments
    Comment,
    /// Can view + comment + trigger workflows + request approvals
    Edit,
    /// Full control including sharing and deletion
    Owner,
}

impl Default for PermissionLevel {
    fn default() -> Self {
        Self::View
    }
}

impl PermissionLevel {
    /// Check if this level allows viewing.
    pub fn can_view(&self) -> bool {
        true // All levels can view
    }

    /// Check if this level allows commenting.
    pub fn can_comment(&self) -> bool {
        matches!(self, Self::Comment | Self::Edit | Self::Owner)
    }

    /// Check if this level allows editing (triggering workflows, etc.).
    pub fn can_edit(&self) -> bool {
        matches!(self, Self::Edit | Self::Owner)
    }

    /// Check if this level allows sharing with others.
    pub fn can_share(&self) -> bool {
        matches!(self, Self::Owner)
    }

    /// Check if this level allows deletion.
    pub fn can_delete(&self) -> bool {
        matches!(self, Self::Owner)
    }
}

/// A share link for external access (guest links).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareLink {
    pub id: ShareLinkId,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub token_hash: String, // Hashed token for security
    pub level: PermissionLevel,
    pub created_by: UserId,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub password_hash: Option<String>,
    pub max_views: Option<u32>,
    pub view_count: u32,
    pub watermark_enabled: bool,
    pub revoked: bool,
}

/// Unique identifier for a share link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShareLinkId(pub Ulid);

impl ShareLinkId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for ShareLinkId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for ShareLinkId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Event recorded when a share link is accessed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareLinkEvent {
    pub id: Ulid,
    pub share_link_id: ShareLinkId,
    pub event_type: ShareLinkEventType,
    pub timestamp: DateTime<Utc>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

/// Types of share link events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShareLinkEventType {
    Viewed,
    Downloaded,
    PasswordFailed,
}

/// Request to create a new share link.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateShareLinkRequest {
    pub case_id: CaseId,
    pub level: PermissionLevel,
    pub expires_in_hours: Option<u32>,
    pub password: Option<String>,
    pub max_views: Option<u32>,
    pub watermark_enabled: bool,
}

/// Response after creating a share link.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateShareLinkResponse {
    pub share_link_id: ShareLinkId,
    pub token: String, // The actual token to share (only returned once)
    pub url: String,
    pub expires_at: Option<DateTime<Utc>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permission_levels() {
        assert!(PermissionLevel::View.can_view());
        assert!(!PermissionLevel::View.can_comment());
        assert!(!PermissionLevel::View.can_edit());

        assert!(PermissionLevel::Comment.can_view());
        assert!(PermissionLevel::Comment.can_comment());
        assert!(!PermissionLevel::Comment.can_edit());

        assert!(PermissionLevel::Edit.can_view());
        assert!(PermissionLevel::Edit.can_comment());
        assert!(PermissionLevel::Edit.can_edit());
        assert!(!PermissionLevel::Edit.can_share());

        assert!(PermissionLevel::Owner.can_view());
        assert!(PermissionLevel::Owner.can_comment());
        assert!(PermissionLevel::Owner.can_edit());
        assert!(PermissionLevel::Owner.can_share());
        assert!(PermissionLevel::Owner.can_delete());
    }

    #[test]
    fn test_permission_ordering() {
        assert!(PermissionLevel::View < PermissionLevel::Comment);
        assert!(PermissionLevel::Comment < PermissionLevel::Edit);
        assert!(PermissionLevel::Edit < PermissionLevel::Owner);
    }
}
