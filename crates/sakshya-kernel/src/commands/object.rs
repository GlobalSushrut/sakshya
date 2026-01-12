//! Object commands: add files to a case.

use crate::commands::append::{AppendContext, EventAppender};
use crate::error::{KernelError, KernelResult};
use crate::object_store::ObjectStore;
use rusqlite::{params, Transaction};
use sakshya_types::{
    event::{Event, EventPayload},
    CaseId, ObjectId, Timestamp,
};
use std::path::Path;

/// Command to add an object (file) to a case.
pub struct AddObjectCommand {
    pub case_id: CaseId,
    pub canonical_name: String,
    pub mime_type: String,
    pub content: Vec<u8>,
    pub folder_path: Option<String>,
    pub occurred_at: Option<Timestamp>,
}

impl AddObjectCommand {
    pub fn new(
        case_id: CaseId,
        canonical_name: impl Into<String>,
        mime_type: impl Into<String>,
        content: Vec<u8>,
    ) -> Self {
        Self {
            case_id,
            canonical_name: canonical_name.into(),
            mime_type: mime_type.into(),
            content,
            folder_path: None,
            occurred_at: None,
        }
    }

    pub fn from_file(
        case_id: CaseId,
        path: impl AsRef<Path>,
        mime_type: impl Into<String>,
    ) -> KernelResult<Self> {
        let path = path.as_ref();
        let canonical_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unnamed")
            .to_string();
        let content = std::fs::read(path)?;

        Ok(Self {
            case_id,
            canonical_name,
            mime_type: mime_type.into(),
            content,
            folder_path: None,
            occurred_at: None,
        })
    }

    pub fn with_occurred_at(mut self, occurred_at: Timestamp) -> Self {
        self.occurred_at = Some(occurred_at);
        self
    }

    pub fn with_folder_path(mut self, folder_path: impl Into<String>) -> Self {
        self.folder_path = Some(folder_path.into());
        self
    }

    /// Execute the command within a transaction.
    pub fn execute(
        self,
        tx: &Transaction<'_>,
        ctx: &AppendContext,
        object_store: &ObjectStore,
    ) -> KernelResult<(ObjectId, Event)> {
        // Verify case exists
        Self::verify_case_exists(tx, &self.case_id)?;

        // Store object content
        let (content_hash, storage_path, byte_size) = object_store.store(&self.content)?;

        let object_id = ObjectId::new();
        let recorded_at = Timestamp::now();

        let folder_path = self.folder_path;
        let occurred_at = self.occurred_at;

        // Create event payload
        let payload = EventPayload::ObjectAdded {
            object_id,
            canonical_name: self.canonical_name.clone(),
            content_hash,
            mime_type: self.mime_type.clone(),
            byte_size,
            folder_path: folder_path.clone(),
            occurred_at,
        };

        // Append event first (to get event_id for source_event_id)
        let event = EventAppender::append(tx, ctx, self.case_id, payload)?;

        // Insert object record
        tx.execute(
            "INSERT INTO objects (
                object_id, tenant_id, case_id, kind, canonical_name,
                content_hash, mime_type, byte_size, folder_path, occurred_at,
                storage_path, source_event_id, recorded_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                object_id.to_string(),
                ctx.tenant_id.to_string(),
                self.case_id.to_string(),
                "file",
                self.canonical_name,
                content_hash.as_bytes().to_vec(),
                self.mime_type,
                byte_size as i64,
                folder_path,
                occurred_at.map(|t| t.to_rfc3339()),
                storage_path.to_string_lossy().to_string(),
                event.event_id.to_string(),
                recorded_at.to_rfc3339(),
            ],
        )?;

        Ok((object_id, event))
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
    fn test_add_object() {
        let (mut db, ctx) = setup_test_db();
        let temp_dir = TempDir::new().unwrap();
        let object_store = ObjectStore::new(temp_dir.path().join("objects")).unwrap();

        // Create a case first
        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Add an object
        let content = b"test file content".to_vec();
        let tx = db.transaction().unwrap();
        let (object_id, event) = AddObjectCommand::new(
            case_id,
            "test.txt",
            "text/plain",
            content.clone(),
        )
        .execute(&tx, &ctx, &object_store)
        .unwrap();
        tx.commit().unwrap();

        // Verify object was stored
        let stored_size: i64 = db
            .conn()
            .query_row(
                "SELECT byte_size FROM objects WHERE object_id = ?",
                [object_id.to_string()],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(stored_size, content.len() as i64);

        // Verify content can be retrieved
        if let EventPayload::ObjectAdded { content_hash, .. } = &event.payload {
            let retrieved = object_store.retrieve(content_hash).unwrap();
            assert_eq!(retrieved, content);
        } else {
            panic!("Expected ObjectAdded payload");
        }
    }

    #[test]
    fn test_object_deduplication() {
        let (mut db, ctx) = setup_test_db();
        let temp_dir = TempDir::new().unwrap();
        let object_store = ObjectStore::new(temp_dir.path().join("objects")).unwrap();

        // Create a case
        let tx = db.transaction().unwrap();
        let (case_id, _) = CreateCaseCommand::new("Test", "incident")
            .execute(&tx, &ctx)
            .unwrap();
        tx.commit().unwrap();

        // Add same content twice with different names
        let content = b"duplicate content".to_vec();

        let tx = db.transaction().unwrap();
        let (_, event1) = AddObjectCommand::new(case_id, "file1.txt", "text/plain", content.clone())
            .execute(&tx, &ctx, &object_store)
            .unwrap();
        tx.commit().unwrap();

        let tx = db.transaction().unwrap();
        let (_, event2) = AddObjectCommand::new(case_id, "file2.txt", "text/plain", content.clone())
            .execute(&tx, &ctx, &object_store)
            .unwrap();
        tx.commit().unwrap();

        // Content hashes should be the same (CAS dedup)
        if let (
            EventPayload::ObjectAdded { content_hash: h1, .. },
            EventPayload::ObjectAdded { content_hash: h2, .. },
        ) = (&event1.payload, &event2.payload)
        {
            assert_eq!(h1, h2);
        } else {
            panic!("Expected ObjectAdded payloads");
        }
    }
}
