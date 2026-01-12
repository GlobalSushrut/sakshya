//! Database connection pool and shared state for cloud services.
//!
//! This module provides a Postgres connection pool that can be shared
//! across all platform services via dependency injection.

#[cfg(feature = "postgres")]
use sqlx::{postgres::PgPoolOptions, PgPool};

use std::sync::Arc;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("Database connection failed: {0}")]
    ConnectionFailed(String),

    #[error("Query failed: {0}")]
    QueryFailed(String),

    #[error("Record not found")]
    NotFound,

    #[error("Constraint violation: {0}")]
    ConstraintViolation(String),

    #[cfg(feature = "postgres")]
    #[error("SQLx error: {0}")]
    Sqlx(#[from] sqlx::Error),
}

pub type DbResult<T> = Result<T, DbError>;

/// Database configuration for Postgres connection pool.
#[derive(Debug, Clone)]
pub struct DbConfig {
    pub database_url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub acquire_timeout_secs: u64,
    pub idle_timeout_secs: u64,
}

impl Default for DbConfig {
    fn default() -> Self {
        Self {
            database_url: String::new(),
            max_connections: 10,
            min_connections: 1,
            acquire_timeout_secs: 30,
            idle_timeout_secs: 600,
        }
    }
}

impl DbConfig {
    pub fn from_env() -> Self {
        Self {
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://localhost/sakshya".to_string()),
            max_connections: std::env::var("DB_MAX_CONNECTIONS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(10),
            min_connections: std::env::var("DB_MIN_CONNECTIONS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(1),
            acquire_timeout_secs: std::env::var("DB_ACQUIRE_TIMEOUT")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(30),
            idle_timeout_secs: std::env::var("DB_IDLE_TIMEOUT")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(600),
        }
    }
}

/// Shared database connection pool.
#[cfg(feature = "postgres")]
#[derive(Clone)]
pub struct DbPool {
    pool: PgPool,
}

#[cfg(feature = "postgres")]
impl DbPool {
    /// Create a new connection pool from configuration.
    pub async fn new(config: &DbConfig) -> DbResult<Self> {
        let pool = PgPoolOptions::new()
            .max_connections(config.max_connections)
            .min_connections(config.min_connections)
            .acquire_timeout(std::time::Duration::from_secs(config.acquire_timeout_secs))
            .idle_timeout(std::time::Duration::from_secs(config.idle_timeout_secs))
            .connect(&config.database_url)
            .await
            .map_err(|e| DbError::ConnectionFailed(e.to_string()))?;

        Ok(Self { pool })
    }

    /// Create a pool from DATABASE_URL environment variable.
    pub async fn from_env() -> DbResult<Self> {
        Self::new(&DbConfig::from_env()).await
    }

    /// Get a reference to the underlying pool.
    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    /// Check if the database is reachable.
    pub async fn health_check(&self) -> DbResult<()> {
        sqlx::query("SELECT 1")
            .execute(&self.pool)
            .await
            .map_err(|e| DbError::QueryFailed(e.to_string()))?;
        Ok(())
    }
}

/// Stub implementation when postgres feature is disabled.
#[cfg(not(feature = "postgres"))]
#[derive(Clone)]
pub struct DbPool;

#[cfg(not(feature = "postgres"))]
impl DbPool {
    pub async fn new(_config: &DbConfig) -> DbResult<Self> {
        Err(DbError::ConnectionFailed(
            "Postgres feature not enabled".to_string(),
        ))
    }

    pub async fn from_env() -> DbResult<Self> {
        Err(DbError::ConnectionFailed(
            "Postgres feature not enabled".to_string(),
        ))
    }

    pub async fn health_check(&self) -> DbResult<()> {
        Err(DbError::ConnectionFailed(
            "Postgres feature not enabled".to_string(),
        ))
    }
}

/// Shared application state for dependency injection.
///
/// This struct holds all shared services and can be cloned cheaply
/// (all inner types are Arc-wrapped or Clone).
#[derive(Clone)]
pub struct SharedState {
    pub db: Arc<DbPool>,
    pub audit: Arc<crate::AuditService>,
    pub authz: Arc<crate::AuthzService>,
    pub usage: Arc<crate::UsageService>,
}

impl SharedState {
    /// Create shared state with the given database pool.
    #[cfg(feature = "postgres")]
    pub fn new(db: DbPool) -> Self {
        let db = Arc::new(db);
        Self {
            db: db.clone(),
            audit: Arc::new(crate::AuditService::new()),
            authz: Arc::new(crate::AuthzService::new()),
            usage: Arc::new(crate::UsageService::new()),
        }
    }

    /// Create shared state from environment configuration.
    #[cfg(feature = "postgres")]
    pub async fn from_env() -> DbResult<Self> {
        let db = DbPool::from_env().await?;
        Ok(Self::new(db))
    }
}

#[cfg(all(test, feature = "postgres"))]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_db_config_from_env() {
        let config = DbConfig::from_env();
        assert!(config.max_connections > 0);
    }
}
