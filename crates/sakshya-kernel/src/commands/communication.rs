//! Communication recording command.

use crate::commands::append::{AppendContext, EventAppender};
use crate::error::{KernelError, KernelResult};
use rusqlite::Transaction;
use sakshya_types::{
    event::{Event, EventPayload},
    CaseId, Timestamp,
};
use tracing::instrument;

/// Command to record a communication (email, call, meeting, etc.).
pub struct RecordCommunicationCommand {
    pub case_id: CaseId,
    pub channel: String,
    pub participants: Vec<String>,
    pub summary: String,
    pub occurred_at: Timestamp,
}

impl RecordCommunicationCommand {
    pub fn new(
        case_id: CaseId,
        channel: impl Into<String>,
        participants: Vec<String>,
        summary: impl Into<String>,
        occurred_at: Timestamp,
    ) -> Self {
        Self {
            case_id,
            channel: channel.into(),
            participants,
            summary: summary.into(),
            occurred_at,
        }
    }

    #[instrument(skip(self, tx, ctx), fields(case_id = %self.case_id, channel = %self.channel))]
    pub fn execute(self, tx: &Transaction<'_>, ctx: &AppendContext) -> KernelResult<Event> {
        Self::verify_case_exists(tx, &self.case_id)?;

        let payload = EventPayload::CommunicationRecorded {
            channel: self.channel,
            participants: self.participants,
            summary: self.summary,
            occurred_at: self.occurred_at,
        };

        EventAppender::append(tx, ctx, self.case_id, payload)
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::CreateCaseCommand;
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
    fn test_record_communication() {
        let (mut db, ctx) = setup_test_db();

        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        let tx = db.transaction().unwrap();
        let event = RecordCommunicationCommand::new(
            case_id,
            "email",
            vec!["alice@example.com".into(), "bob@example.com".into()],
            "Discussed incident timeline",
            Timestamp::now(),
        )
        .execute(&tx, &ctx)
        .unwrap();
        tx.commit().unwrap();

        assert_eq!(event.case_id, case_id);
    }
}
