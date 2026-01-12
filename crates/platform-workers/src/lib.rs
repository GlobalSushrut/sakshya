//! Workers / Job Runtime for scalable execution of heavy or sensitive jobs.
//!
//! Responsibilities:
//! - OCR, transcription, parsing
//! - Hashing/verification checks
//! - Embeddings generation
//! - Redaction pipelines
//! - Malware scanning
//!
//! Every job produces an output artifact with provenance.

pub mod types;
pub mod service;
pub mod provenance;

pub use types::*;
pub use service::JobService;
pub use provenance::*;
