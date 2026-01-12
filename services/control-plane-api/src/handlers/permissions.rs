//! Permission and sharing handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_types::{PermissionLevel, TenantId, UserId};
use sakshya_types::CaseId;

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct GrantPermissionRequest {
    pub tenant_id: String,
    pub user_id: String,
    pub level: String,
    pub granted_by: String,
}

#[derive(Debug, Serialize)]
pub struct PermissionResponse {
    pub permission_id: String,
    pub case_id: String,
    pub user_id: String,
    pub level: String,
    pub granted_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateShareLinkRequest {
    pub tenant_id: String,
    pub created_by: String,
    pub level: Option<String>,
    pub expires_in_hours: Option<u32>,
    pub password: Option<String>,
    pub max_views: Option<u32>,
    pub watermark_enabled: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct ShareLinkResponse {
    pub share_link_id: String,
    pub token: String,
    pub url: String,
    pub expires_at: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ShareValidationResponse {
    pub valid: bool,
    pub case_id: Option<String>,
    pub level: Option<String>,
    pub watermark_enabled: bool,
}

fn parse_permission_level(s: &str) -> PermissionLevel {
    match s.to_lowercase().as_str() {
        "comment" => PermissionLevel::Comment,
        "edit" => PermissionLevel::Edit,
        "owner" => PermissionLevel::Owner,
        _ => PermissionLevel::View,
    }
}

/// POST /v1/cases/:case_id/permissions - Grant permission to a user
pub async fn grant_permission(
    State(state): State<AppState>,
    Path(case_id): Path<String>,
    Json(req): Json<GrantPermissionRequest>,
) -> Result<Json<PermissionResponse>, ApiError> {
    let case_id_parsed = case_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid case ID"))?;
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let user_id = req.user_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid user ID"))?;
    let granted_by = req.granted_by.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid granted_by ID"))?;

    let level = parse_permission_level(&req.level);

    let permission_id = state.authz.grant_permission(
        TenantId::from_ulid(tenant_id),
        CaseId::from_ulid(case_id_parsed),
        UserId::from_ulid(user_id),
        level,
        UserId::from_ulid(granted_by),
    );

    Ok(Json(PermissionResponse {
        permission_id: permission_id.to_string(),
        case_id,
        user_id: req.user_id,
        level: req.level,
        granted_at: chrono::Utc::now().to_rfc3339(),
    }))
}

/// GET /v1/cases/:case_id/permissions - List permissions for a case
pub async fn list_permissions(
    State(state): State<AppState>,
    Path(case_id): Path<String>,
) -> Result<Json<Vec<PermissionResponse>>, ApiError> {
    let case_id_parsed = case_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid case ID"))?;

    // In production, get tenant_id from auth context
    let tenant_id = TenantId::new();

    let permissions = state.authz.list_case_permissions(tenant_id, CaseId::from_ulid(case_id_parsed));

    let responses: Vec<PermissionResponse> = permissions
        .into_iter()
        .map(|p| PermissionResponse {
            permission_id: p.id.to_string(),
            case_id: p.case_id.to_string(),
            user_id: p.user_id.to_string(),
            level: format!("{:?}", p.level).to_lowercase(),
            granted_at: p.granted_at.to_rfc3339(),
        })
        .collect();

    Ok(Json(responses))
}

/// POST /v1/cases/:case_id/shares - Create a share link
pub async fn create_share_link(
    State(state): State<AppState>,
    Path(case_id): Path<String>,
    Json(req): Json<CreateShareLinkRequest>,
) -> Result<Json<ShareLinkResponse>, ApiError> {
    let case_id_parsed = case_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid case ID"))?;
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;
    let created_by = req.created_by.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid created_by ID"))?;

    let level = req.level.as_deref().map(parse_permission_level).unwrap_or(PermissionLevel::View);
    
    let expires_at = req.expires_in_hours.map(|hours| {
        chrono::Utc::now() + chrono::Duration::hours(hours as i64)
    });

    let password_hash = req.password.as_ref().map(|p| {
        blake3::hash(p.as_bytes()).to_hex().to_string()
    });

    let (share_link_id, token) = state.authz.create_share_link(
        TenantId::from_ulid(tenant_id),
        CaseId::from_ulid(case_id_parsed),
        UserId::from_ulid(created_by),
        level,
        expires_at,
        password_hash,
        req.max_views,
        req.watermark_enabled.unwrap_or(false),
    );

    // In production, use actual domain
    let url = format!("https://app.sakshya.io/share/{}", token);

    Ok(Json(ShareLinkResponse {
        share_link_id: share_link_id.to_string(),
        token,
        url,
        expires_at: expires_at.map(|t| t.to_rfc3339()),
    }))
}

/// GET /v1/shares/:token - Validate a share link
pub async fn validate_share(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> Result<Json<ShareValidationResponse>, ApiError> {
    match state.authz.validate_share_link(&token, None) {
        Ok(access) => Ok(Json(ShareValidationResponse {
            valid: true,
            case_id: Some(access.case_id.to_string()),
            level: Some(format!("{:?}", access.level).to_lowercase()),
            watermark_enabled: access.watermark_enabled,
        })),
        Err(e) => Ok(Json(ShareValidationResponse {
            valid: false,
            case_id: None,
            level: None,
            watermark_enabled: false,
        })),
    }
}
