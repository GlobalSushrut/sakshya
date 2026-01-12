//! Job types for the workers execution plane.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use platform_types::TenantId;
use sakshya_types::CaseId;

/// Unique identifier for a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct JobId(pub Ulid);

impl JobId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }

    /// Create a deterministic job ID from inputs (for idempotency).
    pub fn deterministic(tenant_id: TenantId, case_id: CaseId, operation: &str, input_hash: &str) -> Self {
        let input = format!("{}|{}|{}|{}", tenant_id, case_id, operation, input_hash);
        let hash = blake3::hash(input.as_bytes());
        // Use first 16 bytes of hash as ULID-like ID
        let bytes: [u8; 16] = hash.as_bytes()[..16].try_into().unwrap();
        Self(Ulid::from_bytes(bytes))
    }
}

impl Default for JobId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for JobId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// A job in the execution plane.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: JobId,
    pub tenant_id: TenantId,
    pub case_id: CaseId,
    pub operation: JobOperation,
    pub inputs: Vec<JobInput>,
    pub status: JobStatus,
    pub priority: JobPriority,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub outputs: Vec<JobOutput>,
    pub error: Option<String>,
    pub attempts: u32,
    pub max_attempts: u32,
    pub idempotency_key: Option<String>,
}

/// Types of job operations (metered differently).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobOperation {
    /// OCR a PDF or image (metered by pages)
    OcrPdf,
    OcrImage,
    
    /// Transcribe audio/video (metered by minutes)
    TranscribeAudio,
    TranscribeVideo,
    
    /// Parse documents
    ParseDocument,
    ParseEmail,
    
    /// Generate embeddings (metered by tokens)
    EmbedText,
    EmbedDocument,
    
    /// Redaction (metered by compute time)
    RedactImage,
    RedactVideo,
    RedactAudio,
    RedactDocument,
    
    /// Verification
    VerifyHash,
    VerifyExport,
    
    /// Malware scanning
    ScanMalware,
    
    /// Custom operation
    Custom(String),
}

impl JobOperation {
    /// Get the usage meter for this operation.
    pub fn meter(&self) -> platform_types::UsageMeter {
        match self {
            Self::OcrPdf | Self::OcrImage => platform_types::UsageMeter::OcrPages,
            Self::TranscribeAudio | Self::TranscribeVideo => {
                platform_types::UsageMeter::TranscriptionMinutes
            }
            Self::EmbedText | Self::EmbedDocument => platform_types::UsageMeter::EmbeddingTokens,
            _ => platform_types::UsageMeter::ComputeSeconds,
        }
    }
}

/// Job status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Pending,
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
    Retrying,
}

/// Job priority.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobPriority {
    Low,
    Normal,
    High,
    Critical,
}

impl Default for JobPriority {
    fn default() -> Self {
        Self::Normal
    }
}

/// Input to a job (references to objects/artifacts).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobInput {
    pub input_type: JobInputType,
    pub reference: String,
    pub metadata: Option<serde_json::Value>,
}

/// Types of job inputs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobInputType {
    /// Reference to an object in the case (by hash)
    ObjectHash,
    /// Reference to a previous artifact
    ArtifactId,
    /// Reference to an export pack (by seal hash)
    ExportSeal,
    /// Raw data (for small inputs only)
    RawData,
}

/// Output from a job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobOutput {
    pub artifact_id: ArtifactId,
    pub output_type: JobOutputType,
    pub size_bytes: u64,
    pub content_hash: String,
    pub storage_path: String,
}

/// Types of job outputs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobOutputType {
    /// Extracted text
    Text,
    /// Structured JSON
    Json,
    /// Embeddings vector
    Embeddings,
    /// Redacted file
    RedactedFile,
    /// Transcription
    Transcription,
    /// Verification report
    VerificationReport,
    /// Scan report
    ScanReport,
}

/// Unique identifier for an artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ArtifactId(pub Ulid);

impl ArtifactId {
    pub fn new() -> Self {
        Self(Ulid::new())
    }
}

impl Default for ArtifactId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for ArtifactId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Request to submit a job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitJobRequest {
    pub case_id: CaseId,
    pub operation: JobOperation,
    pub inputs: Vec<JobInput>,
    pub priority: Option<JobPriority>,
    pub idempotency_key: Option<String>,
}

/// Response after submitting a job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitJobResponse {
    pub job_id: JobId,
    pub status: JobStatus,
    pub already_exists: bool,
}

/// Job attempt record (for retry tracking).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobAttempt {
    pub job_id: JobId,
    pub attempt_number: u32,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub status: JobStatus,
    pub error: Option<String>,
    pub worker_id: Option<String>,
}
