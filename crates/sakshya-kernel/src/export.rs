//! Deterministic export generation: create verifiable evidence packs.

use crate::error::{KernelError, KernelResult};
use crate::object_store::ObjectStore;
use crate::queries::{get_events_for_case, get_case};
use crate::snapshot::materialize_snapshot;
use rusqlite::Connection;
use sakshya_types::{
    canonical::CanonicalJson,
    crypto::{domain, Blake3Hash},
    CaseId, VersionId,
};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::path::Path;
use tracing::{debug, info, instrument};
use zip::write::SimpleFileOptions;
use zip::ZipWriter;

use crate::snapshot::{
    CommunicationState, MilestoneState, NoteState, ObjectState,
};
use sakshya_types::TenantId;

/// Deterministic snapshot for export (excludes non-deterministic fields like materialized_at).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct DeterministicSnapshot {
    pub case_id: CaseId,
    pub tenant_id: TenantId,
    pub title: String,
    pub category: String,
    pub status: String,
    pub notes: Vec<NoteState>,
    pub objects: Vec<ObjectState>,
    pub communications: Vec<CommunicationState>,
    pub milestones: Vec<MilestoneState>,
    pub event_count: usize,
    pub chain_head_hash: Blake3Hash,
}

/// Export profile determines what's included in the pack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportProfile {
    /// Full export: events, objects, snapshot, manifest
    Full,
    /// Events only: events and manifest (no object blobs)
    EventsOnly,
    /// Minimal: manifest and snapshot only
    Minimal,
}

impl ExportProfile {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::EventsOnly => "events_only",
            Self::Minimal => "minimal",
        }
    }
}

impl std::str::FromStr for ExportProfile {
    type Err = KernelError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "full" => Ok(Self::Full),
            "events_only" | "eventsonly" => Ok(Self::EventsOnly),
            "minimal" => Ok(Self::Minimal),
            _ => Err(KernelError::InvalidState(format!("unknown export profile: {}", s))),
        }
    }
}

/// Export manifest: metadata about the export pack.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportManifest {
    pub version: u32,
    pub case_id: CaseId,
    pub version_id: Option<VersionId>,
    pub profile: String,
    pub event_count: usize,
    pub object_count: usize,
    pub snapshot_hash: Blake3Hash,
    pub chain_head_hash: Blake3Hash,
    pub seal_hash: Blake3Hash,
    pub exported_at: String,
    pub files: Vec<ManifestFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestFile {
    pub path: String,
    pub hash: Blake3Hash,
    pub size: u64,
}

/// Export result.
#[derive(Debug)]
pub struct ExportResult {
    pub seal_hash: Blake3Hash,
    pub manifest: ExportManifest,
    pub output_path: std::path::PathBuf,
}

/// Generate a deterministic export pack.
#[instrument(skip(conn, object_store), fields(case_id = %case_id))]
pub fn generate_export(
    conn: &Connection,
    object_store: &ObjectStore,
    case_id: &CaseId,
    version_id: Option<VersionId>,
    profile: ExportProfile,
    output_dir: &Path,
) -> KernelResult<ExportResult> {
    info!(profile = %profile.as_str(), "Generating export pack");

    // Get case info
    let _case_info = get_case(conn, case_id)?;

    // Get all events
    let events = get_events_for_case(conn, case_id)?;
    if events.is_empty() {
        return Err(KernelError::CaseNotFound(*case_id));
    }

    // Materialize snapshot
    let snapshot = materialize_snapshot(conn, case_id)?;
    let _snapshot_hash = snapshot.compute_hash()?;
    let chain_head_hash = snapshot.chain_head_hash;

    // Collect objects to include
    let objects: Vec<_> = if matches!(profile, ExportProfile::Full) {
        snapshot.objects.iter().filter(|o| o.replaced_by.is_none()).collect()
    } else {
        Vec::new()
    };

    // Create output file
    let filename = format!(
        "{}_{}.sakshya.zip",
        case_id.to_string().replace("cas_", ""),
        chrono::Utc::now().format("%Y%m%d_%H%M%S")
    );
    let output_path = output_dir.join(&filename);
    std::fs::create_dir_all(output_dir)?;

    let file = std::fs::File::create(&output_path)?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .compression_level(Some(6));

    let mut manifest_files: Vec<ManifestFile> = Vec::new();

    // Write events.json (canonical, sorted by recorded_at)
    let events_json = CanonicalJson::serialize(&events)?;
    let events_hash = Blake3Hash::hash(events_json.as_bytes());
    zip.start_file("events.json", options)?;
    zip.write_all(events_json.as_bytes())?;
    manifest_files.push(ManifestFile {
        path: "events.json".into(),
        hash: events_hash,
        size: events_json.as_bytes().len() as u64,
    });
    debug!(hash = %events_hash.short(), "Wrote events.json");

    // Create a deterministic snapshot view (without materialized_at for hashing)
    let snapshot_for_export = DeterministicSnapshot {
        case_id: snapshot.case_id,
        tenant_id: snapshot.tenant_id,
        title: snapshot.title.clone(),
        category: snapshot.category.clone(),
        status: snapshot.status.clone(),
        notes: snapshot.notes.clone(),
        objects: snapshot.objects.clone(),
        communications: snapshot.communications.clone(),
        milestones: snapshot.milestones.clone(),
        event_count: snapshot.event_count,
        chain_head_hash: snapshot.chain_head_hash,
    };

    // Write snapshot.json
    let snapshot_json = CanonicalJson::serialize(&snapshot_for_export)?;
    let deterministic_snapshot_hash = Blake3Hash::hash(snapshot_json.as_bytes());
    zip.start_file("snapshot.json", options)?;
    zip.write_all(snapshot_json.as_bytes())?;
    manifest_files.push(ManifestFile {
        path: "snapshot.json".into(),
        hash: deterministic_snapshot_hash,
        size: snapshot_json.as_bytes().len() as u64,
    });
    debug!(hash = %deterministic_snapshot_hash.short(), "Wrote snapshot.json");

    // Write objects
    if matches!(profile, ExportProfile::Full) {
        zip.add_directory("objects/", options)?;

        for obj in &objects {
            let content = object_store.retrieve(&obj.content_hash)?;
            let obj_path = format!("objects/{}", obj.content_hash.to_hex());

            zip.start_file(&obj_path, options)?;
            zip.write_all(&content)?;

            manifest_files.push(ManifestFile {
                path: obj_path,
                hash: obj.content_hash,
                size: obj.byte_size,
            });
            debug!(hash = %obj.content_hash.short(), name = %obj.canonical_name, "Wrote object");
        }
    }

    // Sort manifest files for determinism
    manifest_files.sort_by(|a, b| a.path.cmp(&b.path));

    // Compute seal hash (hash of all file hashes in order)
    // Use the deterministic snapshot hash, not the one with materialized_at
    let seal_hash = compute_seal_hash(&manifest_files, &deterministic_snapshot_hash, &chain_head_hash);

    // Create manifest
    let manifest = ExportManifest {
        version: 1,
        case_id: *case_id,
        version_id,
        profile: profile.as_str().into(),
        event_count: events.len(),
        object_count: objects.len(),
        snapshot_hash: deterministic_snapshot_hash,
        chain_head_hash,
        seal_hash,
        exported_at: chrono::Utc::now().to_rfc3339(),
        files: manifest_files,
    };

    // Write manifest.json
    let manifest_json = CanonicalJson::serialize(&manifest)?;
    zip.start_file("manifest.json", options)?;
    zip.write_all(manifest_json.as_bytes())?;

    zip.finish()?;

    info!(seal = %seal_hash.short(), path = %output_path.display(), "Export complete");

    Ok(ExportResult {
        seal_hash,
        manifest,
        output_path,
    })
}

/// Compute the seal hash from manifest files.
fn compute_seal_hash(
    files: &[ManifestFile],
    snapshot_hash: &Blake3Hash,
    chain_head_hash: &Blake3Hash,
) -> Blake3Hash {
    let mut hasher = blake3::Hasher::new();
    hasher.update(domain::EXPORT_SEAL);

    // Include snapshot and chain head
    hasher.update(snapshot_hash.as_bytes());
    hasher.update(chain_head_hash.as_bytes());

    // Include all file hashes in order
    for file in files {
        hasher.update(file.path.as_bytes());
        hasher.update(file.hash.as_bytes());
        hasher.update(&file.size.to_le_bytes());
    }

    Blake3Hash::from_bytes(*hasher.finalize().as_bytes())
}

/// Verify an export pack.
#[instrument(skip_all)]
pub fn verify_export_pack(pack_path: &Path) -> KernelResult<ExportManifest> {
    info!(path = %pack_path.display(), "Verifying export pack");

    let file = std::fs::File::open(pack_path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| KernelError::InvalidState(format!("invalid zip: {}", e)))?;

    // Read manifest
    let manifest: ExportManifest = {
        let mut manifest_file = archive
            .by_name("manifest.json")
            .map_err(|_| KernelError::InvalidState("missing manifest.json".into()))?;
        let mut contents = String::new();
        manifest_file.read_to_string(&mut contents)?;
        serde_json::from_str(&contents)?
    };

    // Verify each file hash
    for mf in &manifest.files {
        let mut file = archive
            .by_name(&mf.path)
            .map_err(|_| KernelError::InvalidState(format!("missing file: {}", mf.path)))?;

        let mut contents = Vec::new();
        file.read_to_end(&mut contents)?;

        // For events.json and snapshot.json, we need to parse and re-canonicalize
        // because the stored hash is of the canonical form
        let computed_hash = if mf.path == "events.json" || mf.path == "snapshot.json" {
            // Parse and re-serialize to canonical form
            let value: serde_json::Value = serde_json::from_slice(&contents)?;
            let canonical = CanonicalJson::serialize(&value)?;
            Blake3Hash::hash(canonical.as_bytes())
        } else if mf.path.starts_with("objects/") {
            Blake3Hash::hash_with_domain(domain::OBJECT, &contents)
        } else {
            Blake3Hash::hash(&contents)
        };

        if computed_hash != mf.hash {
            return Err(KernelError::HashMismatch {
                expected: mf.hash.to_hex(),
                actual: computed_hash.to_hex(),
            });
        }
        debug!(path = %mf.path, "File verified");
    }

    // Recompute seal hash
    let computed_seal = compute_seal_hash(
        &manifest.files,
        &manifest.snapshot_hash,
        &manifest.chain_head_hash,
    );

    if computed_seal != manifest.seal_hash {
        return Err(KernelError::HashMismatch {
            expected: manifest.seal_hash.to_hex(),
            actual: computed_seal.to_hex(),
        });
    }

    info!(seal = %manifest.seal_hash.short(), "Export pack verified");
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{AddNoteCommand, AddObjectCommand, AppendContext, CreateCaseCommand};
    use crate::db::Database;
    use sakshya_types::{ActorId, DeviceId, TenantId};
    use tempfile::TempDir;

    fn setup_test_db() -> (Database, AppendContext) {
        let mut db = Database::open_in_memory().unwrap();

        let tenant_id = TenantId::new();
        let actor_id = ActorId::new();
        let device_id = DeviceId::new();

        let tx = db.transaction().unwrap();
        tx.execute(
            "INSERT INTO actors (actor_id, tenant_id, kind, display_name, created_at) VALUES (?, ?, 'human', 'Test User', '2024-01-01T00:00:00Z')",
            [actor_id.to_string(), tenant_id.to_string()],
        ).unwrap();
        tx.execute(
            "INSERT INTO devices (device_id, tenant_id, label, created_at) VALUES (?, ?, 'Test Device', '2024-01-01T00:00:00Z')",
            [device_id.to_string(), tenant_id.to_string()],
        ).unwrap();
        tx.commit().unwrap();

        let ctx = AppendContext {
            tenant_id,
            actor_id,
            device_id,
            signing_key: None,
        };

        (db, ctx)
    }

    #[test]
    fn test_generate_and_verify_export() {
        let (mut db, ctx) = setup_test_db();
        let temp_dir = TempDir::new().unwrap();
        let object_store = ObjectStore::new(temp_dir.path().join("objects")).unwrap();
        let export_dir = temp_dir.path().join("exports");

        // Create case with content
        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test Export", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        let tx = db.transaction().unwrap();
        AddNoteCommand::new(case_id, "Note", "Content")
            .execute(&tx, &ctx)
            .unwrap();
        AddObjectCommand::new(case_id, "test.txt", "text/plain", b"test content".to_vec())
            .execute(&tx, &ctx, &object_store)
            .unwrap();
        tx.commit().unwrap();

        // Generate export
        let result = generate_export(
            db.conn(),
            &object_store,
            &case_id,
            None,
            ExportProfile::Full,
            &export_dir,
        )
        .unwrap();

        assert!(result.output_path.exists());
        assert_eq!(result.manifest.event_count, 3);
        assert_eq!(result.manifest.object_count, 1);

        // Verify export
        let verified = verify_export_pack(&result.output_path).unwrap();
        assert_eq!(verified.seal_hash, result.seal_hash);
    }

    #[test]
    fn test_export_determinism() {
        let (mut db, ctx) = setup_test_db();
        let temp_dir = TempDir::new().unwrap();
        let object_store = ObjectStore::new(temp_dir.path().join("objects")).unwrap();

        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Generate two exports of the SAME case data (no changes between exports)
        let export1 = generate_export(
            db.conn(),
            &object_store,
            &case_id,
            None,
            ExportProfile::EventsOnly,
            &temp_dir.path().join("e1"),
        )
        .unwrap();

        let export2 = generate_export(
            db.conn(),
            &object_store,
            &case_id,
            None,
            ExportProfile::EventsOnly,
            &temp_dir.path().join("e2"),
        )
        .unwrap();

        // Chain head should be the same (case data unchanged)
        assert_eq!(export1.manifest.chain_head_hash, export2.manifest.chain_head_hash);

        // Event count should be the same
        assert_eq!(export1.manifest.event_count, export2.manifest.event_count);

        // File hashes should be identical
        assert_eq!(export1.manifest.files.len(), export2.manifest.files.len());
        for (f1, f2) in export1.manifest.files.iter().zip(export2.manifest.files.iter()) {
            assert_eq!(f1.path, f2.path, "File paths differ");
            assert_eq!(f1.hash, f2.hash, "File hash differs for {}", f1.path);
            assert_eq!(f1.size, f2.size, "File size differs for {}", f1.path);
        }

        // Seal hashes should be identical for same case data (deterministic)
        assert_eq!(export1.seal_hash, export2.seal_hash);
    }

    #[test]
    fn test_export_changes_after_modification() {
        let (mut db, ctx) = setup_test_db();
        let temp_dir = TempDir::new().unwrap();
        let object_store = ObjectStore::new(temp_dir.path().join("objects")).unwrap();

        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Export before modification
        let export1 = generate_export(
            db.conn(),
            &object_store,
            &case_id,
            None,
            ExportProfile::EventsOnly,
            &temp_dir.path().join("e1"),
        )
        .unwrap();

        // Add a note
        let tx = db.transaction().unwrap();
        AddNoteCommand::new(case_id, "New Note", "Content")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Export after modification
        let export2 = generate_export(
            db.conn(),
            &object_store,
            &case_id,
            None,
            ExportProfile::EventsOnly,
            &temp_dir.path().join("e2"),
        )
        .unwrap();

        // Seal hashes should be DIFFERENT after modification
        assert_ne!(export1.seal_hash, export2.seal_hash);
        assert_ne!(export1.manifest.chain_head_hash, export2.manifest.chain_head_hash);
    }
}
