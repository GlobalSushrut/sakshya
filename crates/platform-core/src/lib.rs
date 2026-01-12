//! Platform core services shared across all paid cloud components.
//!
//! This crate provides the foundational services that all platform components use:
//! - Audit logging (append-only, hash-chained)
//! - Usage metering (for billing)
//! - Permission checking
//! - Kernel integration (verification, export handling)
//! - Database connection pool (Postgres, feature-gated)

pub mod audit;
pub mod usage;
pub mod authz;
pub mod kernel_bridge;
pub mod db;

pub use audit::AuditService;
pub use usage::UsageService;
pub use authz::AuthzService;
pub use kernel_bridge::KernelBridge;
pub use db::{DbConfig, DbError, DbPool, DbResult, SharedState};
