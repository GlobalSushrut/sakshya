//! Version creation command: checkpoint a case state.

use crate::commands::append::{AppendContext, EventAppender};
use crate::error::KernelResult;
use crate::snapshot::{materialize_snapshot, save_snapshot};
use rusqlite::{params, Transaction};
use sakshya_types::{
    crypto::Blake3Hash,
    event::{Event, EventPayload},
    CaseId, VersionId, Timestamp,
};
use tracing::{debug, instrument};

/// Command to create a version (checkpoint) of a case.
pub struct CreateVersionCommand {
    pub case_id: CaseId,
    pub purpose: String,
    pub message: String,
}

impl CreateVersionCommand {
    pub fn new(
        case_id: CaseId,
        purpose: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            case_id,
            purpose: purpose.into(),
            message: message.into(),
        }
    }

    /// Execute the command within a transaction.
    #[instrument(skip(self, tx, ctx), fields(case_id = %self.case_id))]
    pub fn execute(
        self,
        tx: &Transaction<'_>,
        ctx: &AppendContext,
    ) -> KernelResult<(VersionId, Event, Blake3Hash)> {
        // Materialize and save snapshot
        let snapshot = materialize_snapshot(tx, &self.case_id)?;
        let snapshot_hash = save_snapshot(tx, &snapshot)?;
        let chain_head_hash = snapshot.chain_head_hash;

        // Get parent version if exists
        let parent_version_id: Option<String> = tx
            .query_row(
                "SELECT version_id FROM case_versions WHERE case_id = ? ORDER BY recorded_at DESC LIMIT 1",
                [self.case_id.to_string()],
                |row| row.get(0),
            )
            .optional()?;

        let parent_version = parent_version_id
            .map(|s| VersionId::parse(&s))
            .transpose()
            .map_err(|e| crate::error::KernelError::InvalidState(e.to_string()))?;

        let version_id = VersionId::new();

        // Create event payload
        let payload = EventPayload::VersionCreated {
            version_id,
            parent_version_id: parent_version,
            snapshot_hash,
            chain_head_hash,
            purpose: self.purpose.clone(),
            message: self.message.clone(),
        };

        // Append event
        let event = EventAppender::append(tx, ctx, self.case_id, payload)?;

        // Insert version record
        let recorded_at = Timestamp::now();
        let signature_bytes: Option<Vec<u8>> = ctx
            .signing_key
            .as_ref()
            .map(|(_, kp)| kp.sign(chain_head_hash.as_bytes()).as_bytes().to_vec());

        tx.execute(
            "INSERT INTO case_versions (
                version_id, tenant_id, case_id, parent_version_id, source_event_id,
                snapshot_hash, chain_head_hash, purpose, message, recorded_at,
                author_actor_id, author_device_id, signing_key_id, signature
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                version_id.to_string(),
                ctx.tenant_id.to_string(),
                self.case_id.to_string(),
                parent_version.map(|v| v.to_string()),
                event.event_id.to_string(),
                snapshot_hash.as_bytes().to_vec(),
                chain_head_hash.as_bytes().to_vec(),
                self.purpose,
                self.message,
                recorded_at.to_rfc3339(),
                ctx.actor_id.to_string(),
                ctx.device_id.to_string(),
                ctx.signing_key.as_ref().map(|(k, _)| k.to_string()),
                signature_bytes,
            ],
        )?;

        debug!(version_id = %version_id, snapshot_hash = %snapshot_hash.short(), "Version created");

        Ok((version_id, event, snapshot_hash))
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
    use crate::commands::{AddNoteCommand, CreateCaseCommand};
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
    fn test_create_version() {
        let (mut db, ctx) = setup_test_db();

        // Create case and add events
        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        let tx = db.transaction().unwrap();
        AddNoteCommand::new(case_id, "Note", "Body")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Create version
        let tx = db.transaction().unwrap();
        let (version_id, event, snapshot_hash) = CreateVersionCommand::new(
            case_id,
            "review",
            "Ready for counsel review",
        )
        .execute(&tx, &ctx)
        .unwrap();
        tx.commit().unwrap();

        // Verify version was created
        let stored_hash: Vec<u8> = db
            .conn()
            .query_row(
                "SELECT snapshot_hash FROM case_versions WHERE version_id = ?",
                [version_id.to_string()],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(stored_hash, snapshot_hash.as_bytes().to_vec());
    }

    #[test]
    fn test_version_chain() {
        let (mut db, ctx) = setup_test_db();

        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Create first version
        let tx = db.transaction().unwrap();
        let (v1, _, _) = CreateVersionCommand::new(case_id, "draft", "Initial draft")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Add more content
        let tx = db.transaction().unwrap();
        AddNoteCommand::new(case_id, "More notes", "More content")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Create second version
        let tx = db.transaction().unwrap();
        let (v2, _, _) = CreateVersionCommand::new(case_id, "final", "Final version")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Verify parent chain
        let parent: Option<String> = db
            .conn()
            .query_row(
                "SELECT parent_version_id FROM case_versions WHERE version_id = ?",
                [v2.to_string()],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(parent, Some(v1.to_string()));
    }
}
