//! AI Workflows - "Agentic n8n for high-risk" with audit-first, approval-first design.
//!
//! Key features:
//! - Durable execution (pause/resume, retries)
//! - Human-in-the-loop gates (approve/reject/needs more info)
//! - Policy engine (block risky steps unless approved)
//! - Full execution trace with inputs/outputs
//!
//! Validated by EU AI Act (Article 12 logging, Article 14 human oversight).

pub mod types;
pub mod service;
pub mod execution;

pub use types::*;
pub use service::WorkflowService;
pub use execution::*;
