//! Authorization service for permission checking.
//!
//! Implements case-level access control with Canva-like permissions.

use platform_types::{
    CasePermission, PermissionId, PermissionLevel, PlatformError, ShareLink, ShareLinkId,
    TenantId, UserId,
};
use sakshya_types::CaseId;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tracing::{info, warn, instrument};

/// Service for checking and managing permissions.
pub struct AuthzService {
    /// Case permissions by (tenant_id, case_id, user_id).
    permissions: Arc<RwLock<HashMap<(TenantId, CaseId, UserId), CasePermission>>>,
    /// Share links by token hash.
    share_links: Arc<RwLock<HashMap<String, ShareLink>>>,
}

impl AuthzService {
    pub fn new() -> Self {
        Self {
            permissions: Arc::new(RwLock::new(HashMap::new())),
            share_links: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Grant permission to a user for a case.
    #[instrument(skip(self), fields(case_id = %case_id, user_id = %user_id, level = ?level))]
    pub fn grant_permission(
        &self,
        tenant_id: TenantId,
        case_id: CaseId,
        user_id: UserId,
        level: PermissionLevel,
        granted_by: UserId,
    ) -> PermissionId {
        let permission = CasePermission {
            id: PermissionId::new(),
            tenant_id,
            case_id,
            user_id,
            level,
            granted_by,
            granted_at: chrono::Utc::now(),
            expires_at: None,
        };

        let permission_id = permission.id;
        let key = (tenant_id, case_id, user_id);

        {
            let mut perms = self.permissions.write().unwrap();
            perms.insert(key, permission);
        }

        info!(
            permission_id = %permission_id,
            "Permission granted"
        );

        permission_id
    }

    /// Revoke permission from a user for a case.
    pub fn revoke_permission(
        &self,
        tenant_id: TenantId,
        case_id: CaseId,
        user_id: UserId,
    ) -> bool {
        let key = (tenant_id, case_id, user_id);
        let mut perms = self.permissions.write().unwrap();
        perms.remove(&key).is_some()
    }

    /// Check if a user has at least the specified permission level for a case.
    #[instrument(skip(self), fields(case_id = %case_id, user_id = %user_id, required = ?required_level))]
    pub fn check_permission(
        &self,
        tenant_id: TenantId,
        case_id: CaseId,
        user_id: UserId,
        required_level: PermissionLevel,
    ) -> Result<(), PlatformError> {
        let key = (tenant_id, case_id, user_id);
        let perms = self.permissions.read().unwrap();

        match perms.get(&key) {
            Some(perm) => {
                if perm.level >= required_level {
                    Ok(())
                } else {
                    warn!(
                        user_id = %user_id,
                        case_id = %case_id,
                        has_level = ?perm.level,
                        required_level = ?required_level,
                        "Insufficient permission"
                    );
                    Err(PlatformError::permission_denied(format!(
                        "User {} has {:?} but requires {:?} for case {}",
                        user_id, perm.level, required_level, case_id
                    )))
                }
            }
            None => {
                warn!(
                    user_id = %user_id,
                    case_id = %case_id,
                    "No permission found"
                );
                Err(PlatformError::permission_denied(format!(
                    "User {} has no permission for case {}",
                    user_id, case_id
                )))
            }
        }
    }

    /// Get the permission level for a user on a case.
    pub fn get_permission_level(
        &self,
        tenant_id: TenantId,
        case_id: CaseId,
        user_id: UserId,
    ) -> Option<PermissionLevel> {
        let key = (tenant_id, case_id, user_id);
        let perms = self.permissions.read().unwrap();
        perms.get(&key).map(|p| p.level)
    }

    /// List all permissions for a case.
    pub fn list_case_permissions(
        &self,
        tenant_id: TenantId,
        case_id: CaseId,
    ) -> Vec<CasePermission> {
        let perms = self.permissions.read().unwrap();
        perms
            .values()
            .filter(|p| p.tenant_id == tenant_id && p.case_id == case_id)
            .cloned()
            .collect()
    }

    /// List all cases a user has access to.
    pub fn list_user_cases(
        &self,
        tenant_id: TenantId,
        user_id: UserId,
    ) -> Vec<(CaseId, PermissionLevel)> {
        let perms = self.permissions.read().unwrap();
        perms
            .values()
            .filter(|p| p.tenant_id == tenant_id && p.user_id == user_id)
            .map(|p| (p.case_id, p.level))
            .collect()
    }

    /// Create a share link for external access.
    pub fn create_share_link(
        &self,
        tenant_id: TenantId,
        case_id: CaseId,
        created_by: UserId,
        level: PermissionLevel,
        expires_at: Option<chrono::DateTime<chrono::Utc>>,
        password_hash: Option<String>,
        max_views: Option<u32>,
        watermark_enabled: bool,
    ) -> (ShareLinkId, String) {
        // Generate a secure random token
        let token = ulid::Ulid::new().to_string();
        let token_hash = blake3::hash(token.as_bytes()).to_hex().to_string();

        let share_link = ShareLink {
            id: ShareLinkId::new(),
            tenant_id,
            case_id,
            token_hash: token_hash.clone(),
            level,
            created_by,
            created_at: chrono::Utc::now(),
            expires_at,
            password_hash,
            max_views,
            view_count: 0,
            watermark_enabled,
            revoked: false,
        };

        let share_link_id = share_link.id;

        {
            let mut links = self.share_links.write().unwrap();
            links.insert(token_hash, share_link);
        }

        info!(
            share_link_id = %share_link_id,
            case_id = %case_id,
            "Share link created"
        );

        (share_link_id, token)
    }

    /// Validate a share link token and return the associated case access.
    pub fn validate_share_link(
        &self,
        token: &str,
        password: Option<&str>,
    ) -> Result<ShareLinkAccess, PlatformError> {
        let token_hash = blake3::hash(token.as_bytes()).to_hex().to_string();

        let mut links = self.share_links.write().unwrap();
        let link = links
            .get_mut(&token_hash)
            .ok_or(PlatformError::ShareLinkNotFound)?;

        // Check if revoked
        if link.revoked {
            return Err(PlatformError::ShareLinkRevoked);
        }

        // Check expiry
        if let Some(expires_at) = link.expires_at {
            if chrono::Utc::now() > expires_at {
                return Err(PlatformError::ShareLinkExpired);
            }
        }

        // Check max views
        if let Some(max_views) = link.max_views {
            if link.view_count >= max_views {
                return Err(PlatformError::MaxViewsExceeded);
            }
        }

        // Check password
        if let Some(ref expected_hash) = link.password_hash {
            match password {
                Some(pwd) => {
                    let pwd_hash = blake3::hash(pwd.as_bytes()).to_hex().to_string();
                    if &pwd_hash != expected_hash {
                        return Err(PlatformError::InvalidPassword);
                    }
                }
                None => return Err(PlatformError::InvalidPassword),
            }
        }

        // Increment view count
        link.view_count += 1;

        Ok(ShareLinkAccess {
            tenant_id: link.tenant_id,
            case_id: link.case_id,
            level: link.level,
            watermark_enabled: link.watermark_enabled,
        })
    }

    /// Revoke a share link.
    pub fn revoke_share_link(&self, share_link_id: ShareLinkId) -> bool {
        let mut links = self.share_links.write().unwrap();
        for link in links.values_mut() {
            if link.id == share_link_id {
                link.revoked = true;
                return true;
            }
        }
        false
    }

    /// List all share links for a case.
    pub fn list_share_links(
        &self,
        tenant_id: TenantId,
        case_id: CaseId,
    ) -> Vec<ShareLink> {
        let links = self.share_links.read().unwrap();
        links
            .values()
            .filter(|l| l.tenant_id == tenant_id && l.case_id == case_id)
            .cloned()
            .collect()
    }
}

impl Default for AuthzService {
    fn default() -> Self {
        Self::new()
    }
}

/// Access granted by a share link.
#[derive(Debug, Clone)]
pub struct ShareLinkAccess {
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub level: PermissionLevel,
    pub watermark_enabled: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_permission_grant_and_check() {
        let service = AuthzService::new();
        let tenant_id = TenantId::new();
        let case_id = CaseId::new();
        let user_id = UserId::new();
        let admin_id = UserId::new();

        // Grant view permission
        service.grant_permission(
            tenant_id,
            case_id,
            user_id,
            PermissionLevel::View,
            admin_id,
        );

        // Check view - should pass
        assert!(service
            .check_permission(tenant_id, case_id, user_id, PermissionLevel::View)
            .is_ok());

        // Check edit - should fail
        assert!(service
            .check_permission(tenant_id, case_id, user_id, PermissionLevel::Edit)
            .is_err());
    }

    #[test]
    fn test_share_link() {
        let service = AuthzService::new();
        let tenant_id = TenantId::new();
        let case_id = CaseId::new();
        let user_id = UserId::new();

        // Create share link
        let (_, token) = service.create_share_link(
            tenant_id,
            case_id,
            user_id,
            PermissionLevel::View,
            None,
            None,
            Some(2), // Max 2 views
            false,
        );

        // First access - should work
        let access1 = service.validate_share_link(&token, None);
        assert!(access1.is_ok());

        // Second access - should work
        let access2 = service.validate_share_link(&token, None);
        assert!(access2.is_ok());

        // Third access - should fail (max views exceeded)
        let access3 = service.validate_share_link(&token, None);
        assert!(matches!(access3, Err(PlatformError::MaxViewsExceeded)));
    }
}
