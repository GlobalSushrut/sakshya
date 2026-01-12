//! Kernel error types.

use sakshya_types::{CaseId, EventId, ObjectId};
use thiserror::Error;

pub type KernelResult<T> = Result<T, KernelError>;

#[derive(Debug, Error)]
pub enum KernelError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("case not found: {0}")]
    CaseNotFound(CaseId),

    #[error("event not found: {0}")]
    EventNotFound(EventId),

    #[error("object not found: {0}")]
    ObjectNotFound(ObjectId),

    #[error("reference not found: {reference_type} {reference_id}")]
    ReferenceNotFound {
        reference_type: &'static str,
        reference_id: String,
    },

    #[error("chain integrity error: {0}")]
    ChainIntegrity(String),

    #[error("hash mismatch: expected {expected}, got {actual}")]
    HashMismatch { expected: String, actual: String },

    #[error("signature verification failed")]
    SignatureVerificationFailed,

    #[error("missing signature for signed event")]
    MissingSignature,

    #[error("invalid event type: {0}")]
    InvalidEventType(String),

    #[error("policy violation: {0}")]
    PolicyViolation(String),

    #[error("access denied: {0}")]
    AccessDenied(String),

    #[error("object store error: {0}")]
    ObjectStore(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("zip error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("invalid state: {0}")]
    InvalidState(String),

    #[error("verification failed: {0}")]
    VerificationFailed(String),
}
