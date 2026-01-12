//! Case commands: create, rename, change status.

use crate::commands::append::{AppendContext, EventAppender};
use crate::error::{KernelError, KernelResult};
use rusqlite::{params, Transaction};
use sakshya_types::{
    event::{Event, EventPayload},
    CaseId, Timestamp,
};

/// Command to create a new case.
pub struct CreateCaseCommand {
    pub title: String,
    pub category: String,
    pub status: String,
}

impl CreateCaseCommand {
    pub fn new(title: impl Into<String>, category: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            category: category.into(),
            status: "open".to_string(),
        }
    }

    pub fn with_status(mut self, status: impl Into<String>) -> Self {
        self.status = status.into();
        self
    }

    /// Execute the command within a transaction.
    pub fn execute(self, tx: &Transaction<'_>, ctx: &AppendContext) -> KernelResult<(CaseId, Event)> {
        let case_id = CaseId::new();
        let created_at = Timestamp::now();

        // Insert case registry entry
        tx.execute(
            "INSERT INTO cases (case_id, tenant_id, title, category, status, created_at, created_by, created_device_id)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                case_id.to_string(),
                ctx.tenant_id.to_string(),
                &self.title,
                &self.category,
                &self.status,
                created_at.to_rfc3339(),
                ctx.actor_id.to_string(),
                ctx.device_id.to_string(),
            ],
        )?;

        // Grant owner ACL to creator
        tx.execute(
            "INSERT INTO case_acl (tenant_id, case_id, actor_id, role, granted_at)
             VALUES (?, ?, ?, 'owner', ?)",
            params![
                ctx.tenant_id.to_string(),
                case_id.to_string(),
                ctx.actor_id.to_string(),
                created_at.to_rfc3339(),
            ],
        )?;

        // Append CaseCreated event
        let payload = EventPayload::CaseCreated {
            title: self.title,
            category: self.category,
            status: self.status,
        };

        let event = EventAppender::append(tx, ctx, case_id, payload)?;

        Ok((case_id, event))
    }
}

/// Command to rename a case.
pub struct RenameCaseCommand {
    pub case_id: CaseId,
    pub new_title: String,
}

impl RenameCaseCommand {
    pub fn new(case_id: CaseId, new_title: impl Into<String>) -> Self {
        Self {
            case_id,
            new_title: new_title.into(),
        }
    }

    /// Execute the command within a transaction.
    pub fn execute(self, tx: &Transaction<'_>, ctx: &AppendContext) -> KernelResult<Event> {
        // Get current title
        let old_title: String = tx
            .query_row(
                "SELECT title FROM cases WHERE case_id = ? AND tenant_id = ?",
                params![self.case_id.to_string(), ctx.tenant_id.to_string()],
                |row| row.get(0),
            )
            .map_err(|_| KernelError::CaseNotFound(self.case_id))?;

        // Update case title
        tx.execute(
            "UPDATE cases SET title = ? WHERE case_id = ? AND tenant_id = ?",
            params![
                &self.new_title,
                self.case_id.to_string(),
                ctx.tenant_id.to_string(),
            ],
        )?;

        // Append CaseRenamed event
        let payload = EventPayload::CaseRenamed {
            old_title,
            new_title: self.new_title,
        };

        EventAppender::append(tx, ctx, self.case_id, payload)
    }
}

/// Command to change case status.
pub struct ChangeStatusCommand {
    pub case_id: CaseId,
    pub new_status: String,
}

impl ChangeStatusCommand {
    pub fn new(case_id: CaseId, new_status: impl Into<String>) -> Self {
        Self {
            case_id,
            new_status: new_status.into(),
        }
    }

    /// Execute the command within a transaction.
    pub fn execute(self, tx: &Transaction<'_>, ctx: &AppendContext) -> KernelResult<Event> {
        // Get current status
        let old_status: String = tx
            .query_row(
                "SELECT status FROM cases WHERE case_id = ? AND tenant_id = ?",
                params![self.case_id.to_string(), ctx.tenant_id.to_string()],
                |row| row.get(0),
            )
            .map_err(|_| KernelError::CaseNotFound(self.case_id))?;

        // Update case status
        tx.execute(
            "UPDATE cases SET status = ? WHERE case_id = ? AND tenant_id = ?",
            params![
                &self.new_status,
                self.case_id.to_string(),
                ctx.tenant_id.to_string(),
            ],
        )?;

        // Append StatusChanged event
        let payload = EventPayload::StatusChanged {
            old_status,
            new_status: self.new_status,
        };

        EventAppender::append(tx, ctx, self.case_id, payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use sakshya_types::{ActorId, DeviceId, TenantId};

    fn setup_test_db() -> (Database, TenantId, ActorId, DeviceId) {
        let mut db = Database::open_in_memory().unwrap();

        let tenant_id = TenantId::new();
        let actor_id = ActorId::new();
        let device_id = DeviceId::new();

        // Insert test actor and device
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

        (db, tenant_id, actor_id, device_id)
    }

    #[test]
    fn test_create_case() {
        let (mut db, tenant_id, actor_id, device_id) = setup_test_db();

        let ctx = AppendContext {
            tenant_id,
            actor_id,
            device_id,
            signing_key: None,
        };

        let cmd = CreateCaseCommand::new("Test Case", "incident");

        let tx = db.transaction().unwrap();
        let (case_id, event) = cmd.execute(&tx, &ctx).unwrap();
        tx.commit().unwrap();

        // Verify case was created
        let title: String = db
            .conn()
            .query_row(
                "SELECT title FROM cases WHERE case_id = ?",
                [case_id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(title, "Test Case");

        // Verify event was appended
        assert_eq!(event.case_id, case_id);
        assert!(event.prev_event_hash.is_none()); // First event
    }
}
