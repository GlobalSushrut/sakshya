//! Note commands: add and correct notes.

use crate::commands::append::{AppendContext, EventAppender};
use crate::error::{KernelError, KernelResult};
use rusqlite::Transaction;
use sakshya_types::{
    event::{Event, EventPayload},
    CaseId, EventId, Timestamp,
};

/// Command to add a note to a case.
pub struct AddNoteCommand {
    pub case_id: CaseId,
    pub title: String,
    pub body: String,
    pub occurred_at: Option<Timestamp>,
}

impl AddNoteCommand {
    pub fn new(case_id: CaseId, title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            case_id,
            title: title.into(),
            body: body.into(),
            occurred_at: None,
        }
    }

    pub fn with_occurred_at(mut self, occurred_at: Timestamp) -> Self {
        self.occurred_at = Some(occurred_at);
        self
    }

    pub fn execute(self, tx: &Transaction<'_>, ctx: &AppendContext) -> KernelResult<Event> {
        // Verify case exists
        Self::verify_case_exists(tx, &self.case_id)?;

        let payload = EventPayload::NoteAdded {
            title: self.title,
            body: self.body,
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

/// Command to correct a note (creates a correction event referencing the original).
pub struct CorrectNoteCommand {
    pub case_id: CaseId,
    pub original_event_id: EventId,
    pub title: String,
    pub body: String,
    pub correction_reason: String,
}

impl CorrectNoteCommand {
    pub fn new(
        case_id: CaseId,
        original_event_id: EventId,
        title: impl Into<String>,
        body: impl Into<String>,
        correction_reason: impl Into<String>,
    ) -> Self {
        Self {
            case_id,
            original_event_id,
            title: title.into(),
            body: body.into(),
            correction_reason: correction_reason.into(),
        }
    }

    pub fn execute(self, tx: &Transaction<'_>, ctx: &AppendContext) -> KernelResult<Event> {
        // Verify case exists
        Self::verify_case_exists(tx, &self.case_id)?;

        // Verify original event exists and is a NoteAdded event
        Self::verify_original_event(tx, &self.case_id, &self.original_event_id)?;

        let payload = EventPayload::NoteCorrected {
            original_event_id: self.original_event_id,
            title: self.title,
            body: self.body,
            correction_reason: self.correction_reason,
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

    fn verify_original_event(
        tx: &Transaction<'_>,
        case_id: &CaseId,
        event_id: &EventId,
    ) -> KernelResult<()> {
        let event_type: Option<String> = tx
            .query_row(
                "SELECT event_type FROM case_event_log WHERE event_id = ? AND case_id = ?",
                [event_id.to_string(), case_id.to_string()],
                |row| row.get(0),
            )
            .optional()?;

        match event_type {
            None => Err(KernelError::ReferenceNotFound {
                reference_type: "event",
                reference_id: event_id.to_string(),
            }),
            Some(et) if et != "NoteAdded" => Err(KernelError::InvalidState(format!(
                "cannot correct event of type '{}', expected 'NoteAdded'",
                et
            ))),
            Some(_) => Ok(()),
        }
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
    fn test_add_note() {
        let (mut db, ctx) = setup_test_db();

        // Create a case first
        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Add a note
        let tx = db.transaction().unwrap();
        let event = AddNoteCommand::new(case_id, "Note Title", "Note body content")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        assert_eq!(event.case_id, case_id);
        assert!(event.prev_event_hash.is_some()); // Not the first event
    }

    #[test]
    fn test_correct_note() {
        let (mut db, ctx) = setup_test_db();

        // Create case and note
        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        let note_event = AddNoteCommand::new(case_id, "Original", "Original body")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Correct the note
        let tx = db.transaction().unwrap();
        let correction = CorrectNoteCommand::new(
            case_id,
            note_event.event_id,
            "Corrected Title",
            "Corrected body",
            "Fixed typo",
        )
        .execute(&tx, &ctx)
        .unwrap();
        tx.commit().unwrap();

        assert_eq!(correction.case_id, case_id);
    }

    #[test]
    fn test_add_note_case_not_found() {
        let (mut db, ctx) = setup_test_db();

        let fake_case_id = CaseId::new();
        let tx = db.transaction().unwrap();
        let result = AddNoteCommand::new(fake_case_id, "Title", "Body").execute(&tx, &ctx);

        assert!(matches!(result, Err(KernelError::CaseNotFound(_))));
    }
}
