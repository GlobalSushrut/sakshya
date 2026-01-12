//! AI Agents - Accountable High-Risk Agents with full traceability.
//!
//! Key principles:
//! - Agents run inside workflows (never standalone for high-risk actions)
//! - Every tool call is logged with inputs/outputs
//! - High-impact actions require human approval
//! - All responses must cite evidence
//! - Token budgets and rate limits enforced
//!
//! Validated by EU AI Act Article 12 (logging) and Article 14 (human oversight).

pub mod types;
pub mod tools;
pub mod service;
pub mod trace;

pub use types::*;
pub use tools::*;
pub use service::AgentService;
pub use trace::*;
