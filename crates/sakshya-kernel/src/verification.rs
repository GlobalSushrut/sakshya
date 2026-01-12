//! Verification: validate chain integrity for cases and export packs.

use crate::error::KernelResult;
use crate::object_store::ObjectStore;
use crate::queries::{get_events_for_case, get_chain_head};
use rusqlite::Connection;
use sakshya_types::{
    canonical::CanonicalJson,
    crypto::{domain, Blake3Hash, Ed25519PublicKey},
    CaseId,
};
use serde::{Deserialize, Serialize};

/// Verification report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationReport {
    pub status: VerificationStatus,
    pub checks: Vec<VerificationCheck>,
    pub first_error: Option<String>,
    pub events_verified: usize,
    pub objects_verified: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VerificationStatus {
    Ok,
    Broken,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationCheck {
    pub name: String,
    pub passed: bool,
    pub details: Option<String>,
}

impl VerificationReport {
    fn new() -> Self {
        Self {
            status: VerificationStatus::Ok,
            checks: Vec::new(),
            first_error: None,
            events_verified: 0,
            objects_verified: 0,
        }
    }

    fn add_check(&mut self, name: impl Into<String>, passed: bool, details: Option<String>) {
        let name = name.into();
        if !passed && self.first_error.is_none() {
            self.first_error = Some(details.clone().unwrap_or_else(|| name.clone()));
            self.status = VerificationStatus::Broken;
        }
        self.checks.push(VerificationCheck {
            name,
            passed,
            details,
        });
    }
}

/// Verify a case's event chain integrity.
pub fn verify_case(
    conn: &Connection,
    case_id: &CaseId,
    object_store: Option<&ObjectStore>,
    public_keys: &dyn Fn(&str) -> Option<Ed25519PublicKey>,
) -> KernelResult<VerificationReport> {
    let mut report = VerificationReport::new();

    // Get all events for the case
    let events = get_events_for_case(conn, case_id)?;

    if events.is_empty() {
        report.add_check("events_exist", false, Some("No events found for case".into()));
        return Ok(report);
    }

    report.add_check("events_exist", true, Some(format!("{} events found", events.len())));

    // Verify chain integrity
    let mut prev_event_hash: Option<Blake3Hash> = None;
    let mut prev_chain_head: Option<Blake3Hash> = None;

    for (i, event) in events.iter().enumerate() {
        // Verify prev_event_hash links correctly
        if event.prev_event_hash != prev_event_hash {
            report.add_check(
                format!("event_{}_prev_hash", i),
                false,
                Some(format!(
                    "Event {} prev_event_hash mismatch: expected {:?}, got {:?}",
                    event.event_id, prev_event_hash, event.prev_event_hash
                )),
            );
        }

        // Recompute event hash
        let canonical_payload = CanonicalJson::serialize(&event.payload)?;
        let computed_event_hash = compute_event_hash(
            &event.event_id.to_string(),
            &event.case_id.to_string(),
            &event.actor_id.to_string(),
            &event.device_id.to_string(),
            &event.recorded_at.to_rfc3339(),
            prev_event_hash.as_ref(),
            canonical_payload.as_bytes(),
        );

        if computed_event_hash != event.event_hash {
            report.add_check(
                format!("event_{}_hash", i),
                false,
                Some(format!(
                    "Event {} hash mismatch: computed {}, stored {}",
                    event.event_id,
                    computed_event_hash.short(),
                    event.event_hash.short()
                )),
            );
        }

        // Recompute chain head
        let computed_chain_head = compute_chain_head(&event.event_hash, prev_chain_head.as_ref());

        if computed_chain_head != event.chain_head_hash {
            report.add_check(
                format!("event_{}_chain_head", i),
                false,
                Some(format!(
                    "Event {} chain_head mismatch: computed {}, stored {}",
                    event.event_id,
                    computed_chain_head.short(),
                    event.chain_head_hash.short()
                )),
            );
        }

        // Verify signature if present
        if let (Some(key_id), Some(sig)) = (&event.signing_key_id, &event.signature) {
            if let Some(public_key) = public_keys(&key_id.to_string()) {
                if !public_key.verify(event.chain_head_hash.as_bytes(), sig) {
                    report.add_check(
                        format!("event_{}_signature", i),
                        false,
                        Some(format!("Event {} signature verification failed", event.event_id)),
                    );
                }
            } else {
                report.add_check(
                    format!("event_{}_signature", i),
                    false,
                    Some(format!("Event {} signing key {} not found", event.event_id, key_id)),
                );
            }
        }

        prev_event_hash = Some(event.event_hash);
        prev_chain_head = Some(event.chain_head_hash);
        report.events_verified += 1;
    }

    // Verify final chain head matches stored chain head
    if let Some(stored_chain_head) = get_chain_head(conn, case_id)? {
        if prev_chain_head != Some(stored_chain_head) {
            report.add_check(
                "final_chain_head",
                false,
                Some("Final chain head does not match stored chain head".into()),
            );
        } else {
            report.add_check("final_chain_head", true, None);
        }
    }

    // Verify objects if object store provided
    if let Some(store) = object_store {
        verify_objects(conn, case_id, store, &mut report)?;
    }

    if report.first_error.is_none() {
        report.add_check("chain_integrity", true, Some("All checks passed".into()));
    }

    Ok(report)
}

/// Verify all objects for a case.
fn verify_objects(
    conn: &Connection,
    case_id: &CaseId,
    store: &ObjectStore,
    report: &mut VerificationReport,
) -> KernelResult<()> {
    let mut stmt = conn.prepare(
        "SELECT object_id, content_hash FROM objects WHERE case_id = ?",
    )?;

    let rows = stmt.query_map([case_id.to_string()], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
    })?;

    for row in rows {
        let (object_id, hash_bytes) = row?;
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&hash_bytes);
        let content_hash = Blake3Hash::from_bytes(arr);

        if !store.exists(&content_hash) {
            report.add_check(
                format!("object_{}", object_id),
                false,
                Some(format!("Object {} missing from store", object_id)),
            );
        } else if !store.verify(&content_hash)? {
            report.add_check(
                format!("object_{}", object_id),
                false,
                Some(format!("Object {} content hash mismatch", object_id)),
            );
        } else {
            report.objects_verified += 1;
        }
    }

    if report.objects_verified > 0 {
        report.add_check(
            "objects_integrity",
            true,
            Some(format!("{} objects verified", report.objects_verified)),
        );
    }

    Ok(())
}

/// Compute event hash (must match append.rs implementation).
fn compute_event_hash(
    event_id: &str,
    case_id: &str,
    actor_id: &str,
    device_id: &str,
    recorded_at: &str,
    prev_event_hash: Option<&Blake3Hash>,
    payload_bytes: &[u8],
) -> Blake3Hash {
    let mut hasher = blake3::Hasher::new();
    hasher.update(domain::EVENT);
    hasher.update(event_id.as_bytes());
    hasher.update(case_id.as_bytes());
    hasher.update(actor_id.as_bytes());
    hasher.update(device_id.as_bytes());
    hasher.update(recorded_at.as_bytes());

    if let Some(prev) = prev_event_hash {
        hasher.update(prev.as_bytes());
    } else {
        hasher.update(&[0u8; 32]);
    }

    let len = payload_bytes.len() as u64;
    hasher.update(&len.to_le_bytes());
    hasher.update(payload_bytes);

    Blake3Hash::from_bytes(*hasher.finalize().as_bytes())
}

/// Compute chain head hash (must match append.rs implementation).
fn compute_chain_head(event_hash: &Blake3Hash, prev_chain_head: Option<&Blake3Hash>) -> Blake3Hash {
    let mut hasher = blake3::Hasher::new();
    hasher.update(domain::EVENT);
    hasher.update(b"chain_head:");
    hasher.update(event_hash.as_bytes());

    if let Some(prev) = prev_chain_head {
        hasher.update(prev.as_bytes());
    } else {
        hasher.update(&[0u8; 32]);
    }

    Blake3Hash::from_bytes(*hasher.finalize().as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{AppendContext, CreateCaseCommand, AddNoteCommand};
    use crate::db::Database;
    use sakshya_types::{ActorId, DeviceId, TenantId};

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
    fn test_verify_case_integrity() {
        let (mut db, ctx) = setup_test_db();

        // Create case and add some events
        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        let tx = db.transaction().unwrap();
        AddNoteCommand::new(case_id, "Note 1", "Body 1")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        let tx = db.transaction().unwrap();
        AddNoteCommand::new(case_id, "Note 2", "Body 2")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Verify
        let report = verify_case(db.conn(), &case_id, None, &|_| None).unwrap();

        assert_eq!(report.status, VerificationStatus::Ok);
        assert_eq!(report.events_verified, 3); // CaseCreated + 2 notes
        assert!(report.first_error.is_none());
    }

    #[test]
    fn test_verify_empty_case() {
        let db = Database::open_in_memory().unwrap();
        let case_id = CaseId::new();

        let report = verify_case(db.conn(), &case_id, None, &|_| None).unwrap();

        assert_eq!(report.status, VerificationStatus::Broken);
        assert!(report.first_error.is_some());
    }
}
