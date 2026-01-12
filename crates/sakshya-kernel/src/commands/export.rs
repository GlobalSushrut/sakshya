use crate::commands::append::{AppendContext, EventAppender};
use crate::error::{KernelError, KernelResult};
use crate::export::{generate_export, ExportProfile, ExportResult};
use crate::object_store::ObjectStore;
use rusqlite::{params, Transaction};
use sakshya_types::{
    event::{Event, EventPayload},
    id::ExportId,
    CaseId, VersionId,
};
use std::path::Path;
use tracing::{debug, instrument};

pub struct RecordExportCommand {
    pub case_id: CaseId,
    pub version_id: VersionId,
    pub profile: ExportProfile,
}

impl RecordExportCommand {
    pub fn new(case_id: CaseId, version_id: VersionId, profile: ExportProfile) -> Self {
        Self {
            case_id,
            version_id,
            profile,
        }
    }

    #[instrument(
        skip(self, tx, ctx, object_store, output_dir),
        fields(case_id = %self.case_id, version_id = %self.version_id, profile = %self.profile.as_str())
    )]
    pub fn execute(
        self,
        tx: &Transaction<'_>,
        ctx: &AppendContext,
        object_store: &ObjectStore,
        output_dir: &Path,
    ) -> KernelResult<(ExportId, Event, ExportResult)> {
        Self::verify_case_exists(tx, &self.case_id)?;
        Self::verify_version_belongs_to_case(tx, &self.case_id, &self.version_id)?;

        let export_id = ExportId::new();
        let export_profile = self.profile.as_str().to_string();

        let _requested_event = EventAppender::append(
            tx,
            ctx,
            self.case_id,
            EventPayload::ExportRequested {
                version_id: self.version_id,
                export_profile: export_profile.clone(),
            },
        )?;

        let export_result = generate_export(
            tx,
            object_store,
            &self.case_id,
            Some(self.version_id),
            self.profile,
            output_dir,
        )?;

        let export_path = export_result.output_path.to_string_lossy().to_string();

        let generated_event = EventAppender::append(
            tx,
            ctx,
            self.case_id,
            EventPayload::ExportGenerated {
                version_id: self.version_id,
                export_profile: export_profile.clone(),
                seal_hash: export_result.seal_hash,
                export_path: export_path.clone(),
            },
        )?;

        tx.execute(
            "INSERT INTO exports (
                export_id, tenant_id, case_id, version_id, export_profile,
                seal_hash, export_path,
                source_event_id, recorded_at, actor_id, device_id
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            params![
                export_id.to_string(),
                ctx.tenant_id.to_string(),
                self.case_id.to_string(),
                self.version_id.to_string(),
                export_profile,
                export_result.seal_hash.as_bytes().to_vec(),
                export_path,
                generated_event.event_id.to_string(),
                generated_event.recorded_at.to_rfc3339(),
                ctx.actor_id.to_string(),
                ctx.device_id.to_string(),
            ],
        )?;

        debug!(
            export_id = %export_id,
            seal = %export_result.seal_hash.short(),
            "Export recorded"
        );

        Ok((export_id, generated_event, export_result))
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

    fn verify_version_belongs_to_case(
        tx: &Transaction<'_>,
        case_id: &CaseId,
        version_id: &VersionId,
    ) -> KernelResult<()> {
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM case_versions WHERE case_id = ? AND version_id = ?)",
            params![case_id.to_string(), version_id.to_string()],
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
