//! Citation system for traceable AI responses.
//!
//! Every AI statement should cite event IDs, object hashes, and export seals.

use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::{ChunkCitation, ChunkId, SourceOffsets, SourceType};
use sakshya_types::CaseId;

/// Unique identifier for a citation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CitationId(pub Ulid);

impl CitationId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for CitationId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for CitationId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A citation that can be attached to AI-generated content.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Citation {
    pub id: CitationId,
    pub case_id: CaseId,
    pub source_type: SourceType,
    pub source_ref: String,
    pub offsets: Option<SourceOffsets>,
    pub export_seal: Option<String>,
    pub excerpt: Option<String>,
    pub confidence: f32,
}

impl Citation {
    /// Create a citation from a chunk citation.
    pub fn from_chunk(chunk_id: ChunkId, chunk_citation: &ChunkCitation, excerpt: Option<String>) -> Self {
        Self {
            id: CitationId::new(),
            case_id: chunk_citation.case_id,
            source_type: chunk_citation.source_type.clone(),
            source_ref: chunk_citation.source_ref.clone(),
            offsets: chunk_citation.offsets.clone(),
            export_seal: chunk_citation.source_export_seal.clone(),
            excerpt,
            confidence: 1.0,
        }
    }

    /// Create a citation for an event.
    pub fn event(case_id: CaseId, event_id: impl Into<String>) -> Self {
        Self {
            id: CitationId::new(),
            case_id,
            source_type: SourceType::Event,
            source_ref: event_id.into(),
            offsets: None,
            export_seal: None,
            excerpt: None,
            confidence: 1.0,
        }
    }

    /// Create a citation for an object.
    pub fn object(case_id: CaseId, object_hash: impl Into<String>) -> Self {
        Self {
            id: CitationId::new(),
            case_id,
            source_type: SourceType::Object,
            source_ref: object_hash.into(),
            offsets: None,
            export_seal: None,
            excerpt: None,
            confidence: 1.0,
        }
    }

    /// Create a citation for an artifact.
    pub fn artifact(case_id: CaseId, artifact_id: impl Into<String>) -> Self {
        Self {
            id: CitationId::new(),
            case_id,
            source_type: SourceType::Artifact,
            source_ref: artifact_id.into(),
            offsets: None,
            export_seal: None,
            excerpt: None,
            confidence: 1.0,
        }
    }

    /// Add page offset to the citation.
    pub fn with_page(mut self, page: u32) -> Self {
        self.offsets = Some(SourceOffsets::page(page));
        self
    }

    /// Add line offsets to the citation.
    pub fn with_lines(mut self, start: u32, end: u32) -> Self {
        self.offsets = Some(SourceOffsets::lines(start, end));
        self
    }

    /// Add an excerpt to the citation.
    pub fn with_excerpt(mut self, excerpt: impl Into<String>) -> Self {
        self.excerpt = Some(excerpt.into());
        self
    }

    /// Add export seal for reproducibility.
    pub fn with_seal(mut self, seal: impl Into<String>) -> Self {
        self.export_seal = Some(seal.into());
        self
    }

    /// Set confidence score.
    pub fn with_confidence(mut self, confidence: f32) -> Self {
        self.confidence = confidence;
        self
    }
}

/// A cited statement (text with inline citations).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CitedStatement {
    pub text: String,
    pub citations: Vec<Citation>,
}

impl CitedStatement {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            citations: Vec::new(),
        }
    }

    pub fn with_citation(mut self, citation: Citation) -> Self {
        self.citations.push(citation);
        self
    }

    pub fn add_citation(&mut self, citation: Citation) {
        self.citations.push(citation);
    }
}

/// A cited response (multiple statements with citations).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CitedResponse {
    pub statements: Vec<CitedStatement>,
    pub all_citations: Vec<Citation>,
}

impl CitedResponse {
    pub fn new() -> Self {
        Self {
            statements: Vec::new(),
            all_citations: Vec::new(),
        }
    }

    pub fn add_statement(&mut self, statement: CitedStatement) {
        for citation in &statement.citations {
            if !self.all_citations.iter().any(|c| c.id == citation.id) {
                self.all_citations.push(citation.clone());
            }
        }
        self.statements.push(statement);
    }

    /// Format as markdown with inline citation markers.
    pub fn to_markdown(&self) -> String {
        let mut output = String::new();
        let mut citation_index = 1;
        let mut citation_map: std::collections::HashMap<CitationId, usize> = std::collections::HashMap::new();

        for statement in &self.statements {
            output.push_str(&statement.text);
            for citation in &statement.citations {
                let idx = *citation_map.entry(citation.id).or_insert_with(|| {
                    let i = citation_index;
                    citation_index += 1;
                    i
                });
                output.push_str(&format!(" [{}]", idx));
            }
            output.push('\n');
        }

        if !self.all_citations.is_empty() {
            output.push_str("\n---\n**Citations:**\n");
            for (id, idx) in &citation_map {
                if let Some(citation) = self.all_citations.iter().find(|c| c.id == *id) {
                    output.push_str(&format!(
                        "[{}] {:?}: {}\n",
                        idx, citation.source_type, citation.source_ref
                    ));
                }
            }
        }

        output
    }
}

impl Default for CitedResponse {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_citation_builder() {
        let case_id = CaseId::new();
        let citation = Citation::object(case_id, "abc123hash")
            .with_page(5)
            .with_excerpt("This is the relevant text")
            .with_seal("seal_xyz")
            .with_confidence(0.95);

        assert_eq!(citation.source_type, SourceType::Object);
        assert_eq!(citation.source_ref, "abc123hash");
        assert_eq!(citation.offsets.as_ref().unwrap().page, Some(5));
        assert_eq!(citation.excerpt, Some("This is the relevant text".to_string()));
        assert_eq!(citation.confidence, 0.95);
    }

    #[test]
    fn test_cited_response_markdown() {
        let case_id = CaseId::new();
        
        let mut response = CitedResponse::new();
        
        let stmt1 = CitedStatement::new("The contract was signed on January 15th.")
            .with_citation(Citation::object(case_id, "contract_hash"));
        
        let stmt2 = CitedStatement::new("The payment was received on February 1st.")
            .with_citation(Citation::event(case_id, "event_123"));

        response.add_statement(stmt1);
        response.add_statement(stmt2);

        let markdown = response.to_markdown();
        assert!(markdown.contains("[1]"));
        assert!(markdown.contains("[2]"));
        assert!(markdown.contains("Citations:"));
    }
}
