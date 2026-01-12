use crate::commands::append::{AppendContext, EventAppender};
use crate::error::{KernelError, KernelResult};
use rusqlite::Transaction;
use sakshya_types::{
    event::{Event, EventPayload},
    CaseId, ObjectId, Timestamp,
};

pub struct RecordEvidenceMetadataCommand {
    pub case_id: CaseId,
    pub object_id: ObjectId,
    pub canonical_name: String,
    pub folder_path: Option<String>,
    pub occurred_at: Option<Timestamp>,
    pub collected_by: String,
    pub location: String,
    pub preservation: String,
    pub description: String,
}

impl RecordEvidenceMetadataCommand {
    pub fn new(
        case_id: CaseId,
        object_id: ObjectId,
        canonical_name: impl Into<String>,
        collected_by: impl Into<String>,
        location: impl Into<String>,
        preservation: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            case_id,
            object_id,
            canonical_name: canonical_name.into(),
            folder_path: None,
            occurred_at: None,
            collected_by: collected_by.into(),
            location: location.into(),
            preservation: preservation.into(),
            description: description.into(),
        }
    }

    pub fn with_folder_path(mut self, folder_path: impl Into<String>) -> Self {
        self.folder_path = Some(folder_path.into());
        self
    }

    pub fn with_occurred_at(mut self, occurred_at: Timestamp) -> Self {
        self.occurred_at = Some(occurred_at);
        self
    }

    pub fn execute(self, tx: &Transaction<'_>, ctx: &AppendContext) -> KernelResult<Event> {
        Self::verify_case_exists(tx, &self.case_id)?;
        Self::verify_object_exists(tx, &self.case_id, &self.object_id)?;

        let payload = EventPayload::EvidenceMetadataRecorded {
            object_id: self.object_id,
            canonical_name: self.canonical_name,
            folder_path: self.folder_path,
            occurred_at: self.occurred_at,
            collected_by: self.collected_by,
            location: self.location,
            preservation: self.preservation,
            description: self.description,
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

    fn verify_object_exists(tx: &Transaction<'_>, case_id: &CaseId, object_id: &ObjectId) -> KernelResult<()> {
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM objects WHERE case_id = ? AND object_id = ?)",
            [case_id.to_string(), object_id.to_string()],
            |row| row.get(0),
        )?;

        if !exists {
            return Err(KernelError::InvalidState(format!(
                "Object not found for case: {}",
                object_id
            )));
        }
        Ok(())
    }
}
