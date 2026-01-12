//! Provenance tracking for job artifacts.
//!
//! Every output artifact must reference:
//! - Source export seal and/or source object hash
//! - Tool version (OCR engine version, embedding model id)
//! - Parameters used

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{ArtifactId, JobId, JobOperation};
use platform_types::TenantId;
use sakshya_types::CaseId;

/// Provenance record for a derived artifact.
///
/// This ensures all derived data is traceable back to authoritative evidence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactProvenance {
    pub artifact_id: ArtifactId,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub job_id: JobId,
    pub operation: JobOperation,
    pub created_at: DateTime<Utc>,
    
    /// Source references (what this artifact was derived from)
    pub sources: Vec<ProvenanceSource>,
    
    /// Tool information
    pub tool: ToolInfo,
    
    /// Parameters used for the operation
    pub parameters: serde_json::Value,
    
    /// Content hash of the output (BLAKE3)
    pub content_hash: String,
    
    /// Size in bytes
    pub size_bytes: u64,
}

/// Source of a derived artifact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvenanceSource {
    pub source_type: ProvenanceSourceType,
    pub reference: String,
}

/// Types of provenance sources.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceSourceType {
    /// Original object from the case (by BLAKE3 hash)
    ObjectHash,
    /// Export pack seal hash
    ExportSeal,
    /// Previous artifact
    ArtifactId,
    /// Event ID from the case
    EventId,
}

/// Information about the tool used to create an artifact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInfo {
    pub name: String,
    pub version: String,
    pub model_id: Option<String>,
}

impl ToolInfo {
    pub fn new(name: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            model_id: None,
        }
    }

    pub fn with_model(mut self, model_id: impl Into<String>) -> Self {
        self.model_id = Some(model_id.into());
        self
    }
}

/// Builder for creating provenance records.
pub struct ProvenanceBuilder {
    artifact_id: ArtifactId,
    tenant_id: TenantId,
    case_id: CaseId,
    job_id: JobId,
    operation: JobOperation,
    sources: Vec<ProvenanceSource>,
    tool: ToolInfo,
    parameters: serde_json::Value,
    content_hash: String,
    size_bytes: u64,
}

impl ProvenanceBuilder {
    pub fn new(
        artifact_id: ArtifactId,
        tenant_id: TenantId,
        case_id: CaseId,
        job_id: JobId,
        operation: JobOperation,
        tool: ToolInfo,
    ) -> Self {
        Self {
            artifact_id,
            tenant_id,
            case_id,
            job_id,
            operation,
            sources: Vec::new(),
            tool,
            parameters: serde_json::Value::Null,
            content_hash: String::new(),
            size_bytes: 0,
        }
    }

    pub fn add_source(mut self, source_type: ProvenanceSourceType, reference: impl Into<String>) -> Self {
        self.sources.push(ProvenanceSource {
            source_type,
            reference: reference.into(),
        });
        self
    }

    pub fn from_object(self, object_hash: impl Into<String>) -> Self {
        self.add_source(ProvenanceSourceType::ObjectHash, object_hash)
    }

    pub fn from_export(self, seal_hash: impl Into<String>) -> Self {
        self.add_source(ProvenanceSourceType::ExportSeal, seal_hash)
    }

    pub fn from_artifact(self, artifact_id: ArtifactId) -> Self {
        self.add_source(ProvenanceSourceType::ArtifactId, artifact_id.to_string())
    }

    pub fn parameters(mut self, params: serde_json::Value) -> Self {
        self.parameters = params;
        self
    }

    pub fn content(mut self, hash: impl Into<String>, size: u64) -> Self {
        self.content_hash = hash.into();
        self.size_bytes = size;
        self
    }

    pub fn build(self) -> ArtifactProvenance {
        ArtifactProvenance {
            artifact_id: self.artifact_id,
            tenant_id: self.tenant_id,
            case_id: self.case_id,
            job_id: self.job_id,
            operation: self.operation,
            created_at: Utc::now(),
            sources: self.sources,
            tool: self.tool,
            parameters: self.parameters,
            content_hash: self.content_hash,
            size_bytes: self.size_bytes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_provenance_builder() {
        let artifact_id = ArtifactId::new();
        let tenant_id = TenantId::new();
        let case_id = CaseId::new();
        let job_id = JobId::new();

        let provenance = ProvenanceBuilder::new(
            artifact_id,
            tenant_id,
            case_id,
            job_id,
            JobOperation::OcrPdf,
            ToolInfo::new("tesseract", "5.3.0"),
        )
        .from_object("abc123hash")
        .parameters(serde_json::json!({"language": "eng", "dpi": 300}))
        .content("output_hash_xyz", 1024)
        .build();

        assert_eq!(provenance.sources.len(), 1);
        assert_eq!(provenance.sources[0].source_type, ProvenanceSourceType::ObjectHash);
        assert_eq!(provenance.sources[0].reference, "abc123hash");
        assert_eq!(provenance.tool.name, "tesseract");
        assert_eq!(provenance.size_bytes, 1024);
    }
}
