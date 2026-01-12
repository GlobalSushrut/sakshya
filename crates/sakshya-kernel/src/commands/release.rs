//! Release/handoff recording command.

use crate::commands::append::{AppendContext, EventAppender};
use crate::error::{KernelError, KernelResult};
use rusqlite::{params, Transaction};
use sakshya_types::{
    crypto::Blake3Hash,
    event::{Event, EventPayload},
    id::{ExportId, ReleaseId},
    CaseId, Timestamp, VersionId,
};
use tracing::{debug, instrument};

/// Command to record a release/handoff of an export to a recipient.
pub struct RecordReleaseCommand {
    pub case_id: CaseId,
    pub version_id: VersionId,
    pub export_id: Option<ExportId>,
    pub export_seal: Blake3Hash,
    pub recipient: String,
    pub method: String,
    pub reference: Option<String>,
}

impl RecordReleaseCommand {
    pub fn new(
        case_id: CaseId,
        version_id: VersionId,
        export_seal: Blake3Hash,
        recipient: impl Into<String>,
        method: impl Into<String>,
    ) -> Self {
        Self {
            case_id,
            version_id,
            export_id: None,
            export_seal,
            recipient: recipient.into(),
            method: method.into(),
            reference: None,
        }
    }

    pub fn with_export_id(mut self, export_id: ExportId) -> Self {
        self.export_id = Some(export_id);
        self
    }

    pub fn with_reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }

    #[instrument(skip(self, tx, ctx), fields(case_id = %self.case_id, recipient = %self.recipient))]
    pub fn execute(self, tx: &Transaction<'_>, ctx: &AppendContext) -> KernelResult<(ReleaseId, Event)> {
        // Verify case exists
        Self::verify_case_exists(tx, &self.case_id)?;

        // Verify version exists
        Self::verify_version_exists(tx, &self.version_id)?;

        let release_id = ReleaseId::new();

        // Create event payload
        let payload = EventPayload::ReleaseRecorded {
            version_id: self.version_id,
            export_seal: self.export_seal,
            recipient: self.recipient.clone(),
            method: self.method.clone(),
            reference: self.reference.clone(),
        };

        // Append event
        let event = EventAppender::append(tx, ctx, self.case_id, payload)?;

        // Insert release record
        let recorded_at = Timestamp::now();
        tx.execute(
            "INSERT INTO releases (
                release_id, tenant_id, case_id, version_id, export_id,
                export_seal, recipient, method, reference,
                source_event_id, recorded_at, actor_id, device_id
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                release_id.to_string(),
                ctx.tenant_id.to_string(),
                self.case_id.to_string(),
                self.version_id.to_string(),
                self.export_id.map(|e| e.to_string()),
                self.export_seal.as_bytes().to_vec(),
                self.recipient,
                self.method,
                self.reference,
                event.event_id.to_string(),
                recorded_at.to_rfc3339(),
                ctx.actor_id.to_string(),
                ctx.device_id.to_string(),
            ],
        )?;

        debug!(release_id = %release_id, seal = %self.export_seal.short(), "Release recorded");

        Ok((release_id, event))
    }

    fn verify_case_exists(tx: &Transaction<'_>, case_id: &CaseId) -> KernelResult<()> {
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM cases WHERE case_id = ?)",
            [case_id.to_string()],
            |row| row.get(0),
        )?;

        if !exists {
            return Err(KernelError::CaseNotFound(*case_id));
        }
        Ok(())
    }

    fn verify_version_exists(tx: &Transaction<'_>, version_id: &VersionId) -> KernelResult<()> {
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM case_versions WHERE version_id = ?)",
            [version_id.to_string()],
            |row| row.get(0),
        )?;

        if !exists {
            return Err(KernelError::ReferenceNotFound {
                reference_type: "version",
                reference_id: version_id.to_string(),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::{CreateCaseCommand, CreateVersionCommand};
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
    fn test_record_release() {
        let (mut db, ctx) = setup_test_db();

        // Create case and version
        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        let tx = db.transaction().unwrap();
        let (version_id, _, snapshot_hash) = CreateVersionCommand::new(case_id, "final", "Final")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Record release
        let tx = db.transaction().unwrap();
        let (release_id, event) = RecordReleaseCommand::new(
            case_id,
            version_id,
            snapshot_hash,
            "Legal Counsel",
            "secure_email",
        )
        .with_reference("MATTER-2024-001")
        .execute(&tx, &ctx)
        .unwrap();
        tx.commit().unwrap();

        // Verify release was recorded
        let recipient: String = db
            .conn()
            .query_row(
                "SELECT recipient FROM releases WHERE release_id = ?",
                [release_id.to_string()],
                |row| row.get(0),
            )
            .unwrap();

        assert_eq!(recipient, "Legal Counsel");
    }
}
