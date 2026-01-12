//! SĀKSHYA Kernel: the trusted computing base for append-only evidence logging.
//!
//! The kernel is responsible for:
//! - Event append pipeline with hash chain integrity
//! - Object storage (content-addressed)
//! - Snapshot materialization
//! - Version creation
//! - Export generation
//! - Verification

pub mod commands;
pub mod db;
pub mod error;
pub mod export;
pub mod object_store;
pub mod queries;
pub mod snapshot;
pub mod verification;

pub use db::Database;
pub use error::{KernelError, KernelResult};
pub use export::{generate_export, verify_export_pack, ExportProfile, ExportManifest, ExportResult};
pub use snapshot::{materialize_snapshot, save_snapshot, load_snapshot, CaseSnapshot};
