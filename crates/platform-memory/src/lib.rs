//! AI Evidence Memory ("Case Brain") - queryable memory for AI and humans.
//!
//! Core rule: memory must support **citations** back to authoritative evidence.
//!
//! Responsibilities:
//! - Build indexes from case data (events, notes, object text, entities, timeline)
//! - Provide retrieval APIs (semantic search, keyword search, entity graph)
//! - Provide citation objects (event_id, object_hash, offsets)

pub mod types;
pub mod citation;
pub mod service;

pub use types::*;
pub use citation::*;
pub use service::MemoryService;
