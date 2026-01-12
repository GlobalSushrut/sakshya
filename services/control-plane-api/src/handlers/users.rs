//! User management handlers.

use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use platform_types::{TenantId, User, UserId, UserStatus};

use crate::error::ApiError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateUserRequest {
    pub tenant_id: String,
    pub email: String,
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: String,
    pub tenant_id: String,
    pub email: String,
    pub name: String,
    pub status: String,
    pub created_at: String,
}

impl From<User> for UserResponse {
    fn from(u: User) -> Self {
        Self {
            id: u.id.to_string(),
            tenant_id: u.tenant_id.to_string(),
            email: u.email,
            name: u.name,
            status: format!("{:?}", u.status).to_lowercase(),
            created_at: u.created_at.to_rfc3339(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateInviteRequest {
    pub tenant_id: String,
    pub email: String,
    pub role: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct InviteResponse {
    pub user_id: String,
    pub email: String,
    pub status: String,
    pub invite_token: String,
}

/// POST /v1/users - Create a new user
pub async fn create_user(
    State(_state): State<AppState>,
    Json(req): Json<CreateUserRequest>,
) -> Result<Json<UserResponse>, ApiError> {
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;

    let now = chrono::Utc::now();
    let user = User {
        id: UserId::new(),
        tenant_id: TenantId(tenant_id),
        email: req.email,
        name: req.name,
        created_at: now,
        updated_at: now,
        status: UserStatus::Active,
    };

    // In production, persist to database

    Ok(Json(UserResponse::from(user)))
}

/// GET /v1/users/:user_id - Get user by ID
pub async fn get_user(
    State(_state): State<AppState>,
    Path(user_id): Path<String>,
) -> Result<Json<UserResponse>, ApiError> {
    let id = user_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid user ID"))?;

    // In production, fetch from database
    let user = User {
        id: UserId(id),
        tenant_id: TenantId::new(),
        email: "user@example.com".to_string(),
        name: "Mock User".to_string(),
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        status: UserStatus::Active,
    };

    Ok(Json(UserResponse::from(user)))
}

/// POST /v1/invites - Create an invite for a new user
pub async fn create_invite(
    State(_state): State<AppState>,
    Json(req): Json<CreateInviteRequest>,
) -> Result<Json<InviteResponse>, ApiError> {
    let tenant_id = req.tenant_id.parse::<ulid::Ulid>()
        .map_err(|_| ApiError::bad_request("Invalid tenant ID"))?;

    let user_id = UserId::new();
    let invite_token = ulid::Ulid::new().to_string();

    // In production:
    // 1. Create user with status=Invited
    // 2. Generate secure invite token
    // 3. Send invite email

    Ok(Json(InviteResponse {
        user_id: user_id.to_string(),
        email: req.email,
        status: "invited".to_string(),
        invite_token,
    }))
}
