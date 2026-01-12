//! Snapshot materialization: derive current case state from event log.

use crate::error::{KernelError, KernelResult};
use crate::queries::get_events_for_case;
use rusqlite::{params, Connection, Transaction};
use sakshya_types::{
    canonical::CanonicalJson,
    crypto::{domain, Blake3Hash},
    event::EventPayload,
    CaseId, ObjectId, TenantId, Timestamp,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tracing::{debug, instrument};

/// Materialized case state derived from event log.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseSnapshot {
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
    pub snapshot_version: u32,
    pub materialized_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteState {
    pub event_id: String,
    pub title: String,
    pub body: String,
    pub recorded_at: Timestamp,
    pub corrected_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectState {
    pub object_id: ObjectId,
    pub canonical_name: String,
    pub content_hash: Blake3Hash,
    pub mime_type: String,
    pub byte_size: u64,
    pub recorded_at: Timestamp,
    pub replaced_by: Option<ObjectId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommunicationState {
    pub event_id: String,
    pub channel: String,
    pub participants: Vec<String>,
    pub summary: String,
    pub occurred_at: Timestamp,
    pub recorded_at: Timestamp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MilestoneState {
    pub event_id: String,
    pub title: String,
    pub outcome: String,
    pub occurred_at: Option<Timestamp>,
    pub recorded_at: Timestamp,
}

impl CaseSnapshot {
    /// Compute the snapshot hash (domain-separated).
    pub fn compute_hash(&self) -> KernelResult<Blake3Hash> {
        let canonical = CanonicalJson::serialize(self)?;
        Ok(Blake3Hash::hash_with_domain(domain::SNAPSHOT, canonical.as_bytes()))
    }
}

/// Materialize a snapshot from the event log.
#[instrument(skip(conn), fields(case_id = %case_id))]
pub fn materialize_snapshot(conn: &Connection, case_id: &CaseId) -> KernelResult<CaseSnapshot> {
    let events = get_events_for_case(conn, case_id)?;

    if events.is_empty() {
        return Err(KernelError::CaseNotFound(*case_id));
    }

    let mut title = String::new();
    let mut category = String::new();
    let mut status = String::new();
    let mut tenant_id = events[0].tenant_id;
    let mut notes: Vec<NoteState> = Vec::new();
    let mut note_corrections: HashMap<String, String> = HashMap::new();
    let mut objects: Vec<ObjectState> = Vec::new();
    let mut object_replacements: HashMap<ObjectId, ObjectId> = HashMap::new();
    let mut communications: Vec<CommunicationState> = Vec::new();
    let mut milestones: Vec<MilestoneState> = Vec::new();

    let mut chain_head_hash = events[0].chain_head_hash;

    for event in &events {
        chain_head_hash = event.chain_head_hash;
        tenant_id = event.tenant_id;

        match &event.payload {
            EventPayload::CaseCreated {
                title: t,
                category: c,
                status: s,
            } => {
                title = t.clone();
                category = c.clone();
                status = s.clone();
            }
            EventPayload::CaseRenamed { new_title, .. } => {
                title = new_title.clone();
            }
            EventPayload::StatusChanged { new_status, .. } => {
                status = new_status.clone();
            }
            EventPayload::NoteAdded {
                title: t,
                body: b,
                ..
            } => {
                notes.push(NoteState {
                    event_id: event.event_id.to_string(),
                    title: t.clone(),
                    body: b.clone(),
                    recorded_at: event.recorded_at,
                    corrected_by: None,
                });
            }
            EventPayload::NoteCorrected {
                original_event_id,
                title: t,
                body: b,
                ..
            } => {
                note_corrections.insert(
                    original_event_id.to_string(),
                    event.event_id.to_string(),
                );
                notes.push(NoteState {
                    event_id: event.event_id.to_string(),
                    title: t.clone(),
                    body: b.clone(),
                    recorded_at: event.recorded_at,
                    corrected_by: None,
                });
            }
            EventPayload::ObjectAdded {
                object_id,
                canonical_name,
                content_hash,
                mime_type,
                byte_size,
                ..
            } => {
                objects.push(ObjectState {
                    object_id: *object_id,
                    canonical_name: canonical_name.clone(),
                    content_hash: *content_hash,
                    mime_type: mime_type.clone(),
                    byte_size: *byte_size,
                    recorded_at: event.recorded_at,
                    replaced_by: None,
                });
            }
            EventPayload::ObjectReplaced {
                original_object_id,
                new_object_id,
                canonical_name,
                content_hash,
                mime_type,
                byte_size,
                ..
            } => {
                object_replacements.insert(*original_object_id, *new_object_id);
                objects.push(ObjectState {
                    object_id: *new_object_id,
                    canonical_name: canonical_name.clone(),
                    content_hash: *content_hash,
                    mime_type: mime_type.clone(),
                    byte_size: *byte_size,
                    recorded_at: event.recorded_at,
                    replaced_by: None,
                });
            }
            EventPayload::CommunicationRecorded {
                channel,
                participants,
                summary,
                occurred_at,
            } => {
                communications.push(CommunicationState {
                    event_id: event.event_id.to_string(),
                    channel: channel.clone(),
                    participants: participants.clone(),
                    summary: summary.clone(),
                    occurred_at: *occurred_at,
                    recorded_at: event.recorded_at,
                });
            }
            EventPayload::MilestoneRecorded {
                title: t,
                outcome,
                occurred_at,
            } => {
                milestones.push(MilestoneState {
                    event_id: event.event_id.to_string(),
                    title: t.clone(),
                    outcome: outcome.clone(),
                    occurred_at: *occurred_at,
                    recorded_at: event.recorded_at,
                });
            }
            _ => {
                debug!(event_type = %event.event_type, "Skipping event in snapshot materialization");
            }
        }
    }

    // Apply corrections
    for note in &mut notes {
        if let Some(correction_id) = note_corrections.get(&note.event_id) {
            note.corrected_by = Some(correction_id.clone());
        }
    }

    // Apply object replacements
    for obj in &mut objects {
        if let Some(replacement_id) = object_replacements.get(&obj.object_id) {
            obj.replaced_by = Some(*replacement_id);
        }
    }

    Ok(CaseSnapshot {
        case_id: *case_id,
        tenant_id,
        title,
        category,
        status,
        notes,
        objects,
        communications,
        milestones,
        event_count: events.len(),
        chain_head_hash,
        snapshot_version: 1,
        materialized_at: Timestamp::now(),
    })
}

/// Save a snapshot to the database.
#[instrument(skip(tx, snapshot), fields(case_id = %snapshot.case_id))]
pub fn save_snapshot(tx: &Transaction<'_>, snapshot: &CaseSnapshot) -> KernelResult<Blake3Hash> {
    let canonical = CanonicalJson::serialize(snapshot)?;
    let snapshot_hash = Blake3Hash::hash_with_domain(domain::SNAPSHOT, canonical.as_bytes());

    // Check if snapshot exists
    let exists: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM case_snapshot WHERE case_id = ?)",
        [snapshot.case_id.to_string()],
        |row| row.get(0),
    )?;

    if exists {
        tx.execute(
            "UPDATE case_snapshot SET
                tenant_id = ?,
                snapshot_version = ?,
                materialized_json = ?,
                snapshot_hash = ?,
                chain_head_hash = ?,
                materialized_at = ?
             WHERE case_id = ?",
            params![
                snapshot.tenant_id.to_string(),
                snapshot.snapshot_version,
                canonical.as_str(),
                snapshot_hash.as_bytes().to_vec(),
                snapshot.chain_head_hash.as_bytes().to_vec(),
                snapshot.materialized_at.to_rfc3339(),
                snapshot.case_id.to_string(),
            ],
        )?;
    } else {
        tx.execute(
            "INSERT INTO case_snapshot (
                case_id, tenant_id, snapshot_version, materialized_json,
                snapshot_hash, chain_head_hash, materialized_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![
                snapshot.case_id.to_string(),
                snapshot.tenant_id.to_string(),
                snapshot.snapshot_version,
                canonical.as_str(),
                snapshot_hash.as_bytes().to_vec(),
                snapshot.chain_head_hash.as_bytes().to_vec(),
                snapshot.materialized_at.to_rfc3339(),
            ],
        )?;
    }

    debug!(snapshot_hash = %snapshot_hash.short(), "Snapshot saved");
    Ok(snapshot_hash)
}

/// Load a snapshot from the database.
pub fn load_snapshot(conn: &Connection, case_id: &CaseId) -> KernelResult<Option<CaseSnapshot>> {
    let result: Option<String> = conn
        .query_row(
            "SELECT materialized_json FROM case_snapshot WHERE case_id = ?",
            [case_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    match result {
        Some(json) => {
            let snapshot: CaseSnapshot = serde_json::from_str(&json)?;
            Ok(Some(snapshot))
        }
        None => Ok(None),
    }
}

/// Extension trait for optional query results.
trait OptionalExt<T> {
    fn optional(self) -> Result<Option<T>, rusqlite::Error>;
}

impl<T> OptionalExt<T> for Result<T, rusqlite::Error> {
    fn optional(self) -> Result<Option<T>, rusqlite::Error> {
        match self {
            Ok(v) => Ok(Some(v)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{AddNoteCommand, AppendContext, CreateCaseCommand};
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
    fn test_materialize_snapshot() {
        let (mut db, ctx) = setup_test_db();

        // Create case and add events
        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test Case", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        let tx = db.transaction().unwrap();
        AddNoteCommand::new(case_id, "Note 1", "Body 1")
            .execute(&tx, &ctx)
            .unwrap();
        AddNoteCommand::new(case_id, "Note 2", "Body 2")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Materialize snapshot
        let snapshot = materialize_snapshot(db.conn(), &case_id).unwrap();

        assert_eq!(snapshot.title, "Test Case");
        assert_eq!(snapshot.category, "incident");
        assert_eq!(snapshot.status, "open");
        assert_eq!(snapshot.notes.len(), 2);
        assert_eq!(snapshot.event_count, 3);
    }

    #[test]
    fn test_save_and_load_snapshot() {
        let (mut db, ctx) = setup_test_db();

        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        let snapshot = materialize_snapshot(db.conn(), &case_id).unwrap();

        let tx = db.transaction().unwrap();
        let hash = save_snapshot(&tx, &snapshot).unwrap();
        tx.commit().unwrap();

        let loaded = load_snapshot(db.conn(), &case_id).unwrap().unwrap();
        assert_eq!(loaded.title, snapshot.title);
        assert_eq!(loaded.case_id, snapshot.case_id);
    }
}
