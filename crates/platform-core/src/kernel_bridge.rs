//! Bridge to the OSS kernel for verification and export handling.
//!
//! The cloud platform never "invents evidence" - it only:
//! - Receives export packs
//! - Runs processing with provenance
//! - Returns derived artifacts + citations
//!
//! This bridge ensures the kernel remains authoritative.

use std::path::Path;
use tracing::{info, instrument};

// Re-export kernel types for convenience
pub use sakshya_kernel::export::{ExportProfile, ExportManifest};

/// Bridge to the OSS kernel for cloud services.
pub struct KernelBridge;

impl KernelBridge {
    /// Verify an export pack's integrity.
    ///
    /// This is the primary way the cloud validates evidence from local kernels.
    /// Returns the manifest if verification succeeds, error if it fails.
    #[instrument(skip(export_pack_path))]
    pub fn verify_export_pack(export_pack_path: &Path) -> Result<ExportVerification, KernelBridgeError> {
        // verify_export_pack returns ExportManifest on success (throws on failure)
        let manifest = sakshya_kernel::export::verify_export_pack(export_pack_path)
            .map_err(|e| KernelBridgeError::VerificationFailed(e.to_string()))?;

        info!(
            seal_hash = %manifest.seal_hash,
            "Export pack verified"
        );

        Ok(ExportVerification {
            seal_hash: manifest.seal_hash.to_string(),
            valid: true, // If we got here, verification passed
            case_id: manifest.case_id.to_string(),
            event_count: manifest.event_count,
            object_count: manifest.object_count,
        })
    }

    /// Extract case metadata from an export pack without full verification.
    pub fn extract_metadata(export_pack_path: &Path) -> Result<ExportMetadata, KernelBridgeError> {
        // Read the manifest from the zip
        let file = std::fs::File::open(export_pack_path)
            .map_err(|e| KernelBridgeError::IoError(e.to_string()))?;
        let mut archive = zip::ZipArchive::new(file)
            .map_err(|e| KernelBridgeError::IoError(e.to_string()))?;

        let manifest_file = archive
            .by_name("manifest.json")
            .map_err(|_| KernelBridgeError::InvalidExport("Missing manifest.json".to_string()))?;

        let manifest: serde_json::Value = serde_json::from_reader(manifest_file)
            .map_err(|e| KernelBridgeError::InvalidExport(e.to_string()))?;

        Ok(ExportMetadata {
            case_id: manifest["case_id"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            case_name: manifest["case_name"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            exported_at: manifest["exported_at"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            seal_hash: manifest["seal_hash"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            event_count: manifest["event_count"].as_u64().unwrap_or(0) as usize,
            object_count: manifest["object_count"].as_u64().unwrap_or(0) as usize,
        })
    }
}

/// Result of export pack verification.
#[derive(Debug, Clone)]
pub struct ExportVerification {
    pub seal_hash: String,
    pub valid: bool,
    pub case_id: String,
    pub event_count: usize,
    pub object_count: usize,
}

/// Metadata extracted from an export pack.
#[derive(Debug, Clone)]
pub struct ExportMetadata {
    pub case_id: String,
    pub case_name: String,
    pub exported_at: String,
    pub seal_hash: String,
    pub event_count: usize,
    pub object_count: usize,
}

/// Errors from kernel bridge operations.
#[derive(Debug, thiserror::Error)]
pub enum KernelBridgeError {
    #[error("Verification failed: {0}")]
    VerificationFailed(String),

    #[error("Export failed: {0}")]
    ExportFailed(String),

    #[error("Invalid export: {0}")]
    InvalidExport(String),

    #[error("IO error: {0}")]
    IoError(String),
}
