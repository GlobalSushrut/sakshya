//! Types for the AI Evidence Memory system.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use platform_types::TenantId;
use sakshya_types::CaseId;

/// Unique identifier for a memory index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct IndexId(pub Ulid);

impl IndexId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for IndexId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for IndexId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Unique identifier for a chunk in the index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChunkId(pub Ulid);

impl ChunkId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for ChunkId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for ChunkId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A memory index for a case.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryIndex {
    pub id: IndexId,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub name: String,
    pub status: IndexStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// Export seal hash this index was built from (for reproducibility)
    pub source_export_seal: Option<String>,
    /// Statistics
    pub chunk_count: usize,
    pub total_tokens: usize,
}

/// Status of a memory index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IndexStatus {
    Creating,
    Ingesting,
    Ready,
    Failed,
    Stale,
}

/// A chunk of indexed content with citation metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexedChunk {
    pub id: ChunkId,
    pub index_id: IndexId,
    pub content: String,
    pub embedding: Option<Vec<f32>>,
    pub citation: ChunkCitation,
    pub metadata: ChunkMetadata,
    pub created_at: DateTime<Utc>,
}

/// Citation information for a chunk (traceable back to evidence).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkCitation {
    pub case_id: CaseId,
    pub source_type: SourceType,
    pub source_ref: String,
    pub offsets: Option<SourceOffsets>,
    pub source_export_seal: Option<String>,
}

/// Types of sources for citations.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    /// Event from the case event log
    Event,
    /// Object in the case (by hash)
    Object,
    /// Derived artifact from workers
    Artifact,
    /// Note content
    Note,
    /// Communication record
    Communication,
}

/// Offsets within a source for precise citations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceOffsets {
    /// Page number (for PDFs)
    pub page: Option<u32>,
    /// Line range
    pub start_line: Option<u32>,
    pub end_line: Option<u32>,
    /// Byte range
    pub start_byte: Option<u64>,
    pub end_byte: Option<u64>,
    /// Character range (for text)
    pub start_char: Option<u32>,
    pub end_char: Option<u32>,
}

impl SourceOffsets {
    pub fn page(page: u32) -> Self {
        Self {
            page: Some(page),
            start_line: None,
            end_line: None,
            start_byte: None,
            end_byte: None,
            start_char: None,
            end_char: None,
        }
    }

    pub fn lines(start: u32, end: u32) -> Self {
        Self {
            page: None,
            start_line: Some(start),
            end_line: Some(end),
            start_byte: None,
            end_byte: None,
            start_char: None,
            end_char: None,
        }
    }

    pub fn chars(start: u32, end: u32) -> Self {
        Self {
            page: None,
            start_line: None,
            end_line: None,
            start_byte: None,
            end_byte: None,
            start_char: Some(start),
            end_char: Some(end),
        }
    }
}

/// Metadata for a chunk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkMetadata {
    /// Content type (text, table, image description, etc.)
    pub content_type: String,
    /// Language
    pub language: Option<String>,
    /// Extracted entities
    pub entities: Vec<ExtractedEntity>,
    /// Timestamps mentioned
    pub timestamps: Vec<DateTime<Utc>>,
    /// Custom metadata
    pub custom: serde_json::Value,
}

impl Default for ChunkMetadata {
    fn default() -> Self {
        Self {
            content_type: "text".to_string(),
            language: None,
            entities: Vec::new(),
            timestamps: Vec::new(),
            custom: serde_json::Value::Null,
        }
    }
}

/// An extracted entity (person, organization, location, etc.).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractedEntity {
    pub entity_type: EntityType,
    pub value: String,
    pub confidence: f32,
}

/// Types of entities.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityType {
    Person,
    Organization,
    Location,
    Date,
    Money,
    Email,
    Phone,
    Document,
    Custom(String),
}

/// Query request for the memory.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryRequest {
    pub index_id: IndexId,
    pub query: String,
    pub query_type: QueryType,
    pub limit: Option<usize>,
    pub filters: Option<QueryFilters>,
    pub include_citations: bool,
}

/// Types of queries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryType {
    /// Semantic search using embeddings
    Semantic,
    /// Keyword/full-text search
    Keyword,
    /// Hybrid (semantic + keyword)
    Hybrid,
    /// Entity graph query
    EntityGraph,
}

impl Default for QueryType {
    fn default() -> Self {
        Self::Hybrid
    }
}

/// Filters for queries.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QueryFilters {
    pub source_types: Option<Vec<SourceType>>,
    pub entity_types: Option<Vec<EntityType>>,
    pub date_range: Option<(DateTime<Utc>, DateTime<Utc>)>,
    pub content_types: Option<Vec<String>>,
}

/// Query response with results and citations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResponse {
    pub query_id: Ulid,
    pub results: Vec<QueryResult>,
    pub total_count: usize,
    pub query_time_ms: u64,
}

/// A single query result.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    pub chunk_id: ChunkId,
    pub content: String,
    pub score: f32,
    pub citation: ChunkCitation,
    pub highlights: Vec<String>,
}

/// Request to ingest content into the index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestRequest {
    pub index_id: IndexId,
    pub sources: Vec<IngestSource>,
}

/// A source to ingest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IngestSource {
    pub source_type: SourceType,
    pub source_ref: String,
    pub content: String,
    pub metadata: Option<serde_json::Value>,
}

/// Request to create an index.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateIndexRequest {
    pub case_id: CaseId,
    pub name: String,
    pub source_export_seal: Option<String>,
}
