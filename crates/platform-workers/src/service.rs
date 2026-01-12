//! Job service for managing worker jobs.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tracing::{info, warn, instrument};

use platform_core::{AuditService, UsageService};
use platform_types::{AuditAction, ObjectType, TenantId, UsageMeter, UsageUnit};

use crate::{
    ArtifactId, ArtifactProvenance, Job, JobAttempt, JobId, JobInput, JobOperation,
    JobOutput, JobOutputType, JobPriority, JobStatus, ProvenanceBuilder, ToolInfo,
};
use sakshya_types::CaseId;

/// Service for managing jobs in the execution plane.
pub struct JobService {
    jobs: Arc<RwLock<HashMap<JobId, Job>>>,
    attempts: Arc<RwLock<Vec<JobAttempt>>>,
    provenance: Arc<RwLock<HashMap<ArtifactId, ArtifactProvenance>>>,
    audit: Arc<AuditService>,
    usage: Arc<UsageService>,
}

impl JobService {
    pub fn new(audit: Arc<AuditService>, usage: Arc<UsageService>) -> Self {
        Self {
            jobs: Arc::new(RwLock::new(HashMap::new())),
            attempts: Arc::new(RwLock::new(Vec::new())),
            provenance: Arc::new(RwLock::new(HashMap::new())),
            audit,
            usage,
        }
    }

    /// Submit a new job with idempotency support.
    #[instrument(skip(self, inputs), fields(operation = ?operation))]
    pub fn submit_job(
        &self,
        tenant_id: TenantId,
        actor_id: platform_types::UserId,
        case_id: CaseId,
        operation: JobOperation,
        inputs: Vec<JobInput>,
        priority: JobPriority,
        idempotency_key: Option<String>,
    ) -> SubmitResult {
        // Check for existing job with same idempotency key
        if let Some(ref key) = idempotency_key {
            let jobs = self.jobs.read().unwrap();
            for job in jobs.values() {
                if job.tenant_id == tenant_id
                    && job.idempotency_key.as_ref() == Some(key)
                {
                    return SubmitResult::AlreadyExists(job.id);
                }
            }
        }

        let job_id = JobId::new();
        let job = Job {
            id: job_id,
            tenant_id,
            case_id,
            operation: operation.clone(),
            inputs,
            status: JobStatus::Pending,
            priority,
            created_at: chrono::Utc::now(),
            started_at: None,
            completed_at: None,
            outputs: Vec::new(),
            error: None,
            attempts: 0,
            max_attempts: 3,
            idempotency_key,
        };

        {
            let mut jobs = self.jobs.write().unwrap();
            jobs.insert(job_id, job);
        }

        // Audit the job submission
        self.audit.record(
            tenant_id,
            actor_id,
            AuditAction::JobSubmitted,
            ObjectType::Job,
            job_id.to_string(),
            Some(serde_json::json!({
                "operation": format!("{:?}", operation),
                "case_id": case_id.to_string(),
            })),
        );

        info!(job_id = %job_id, "Job submitted");

        SubmitResult::Created(job_id)
    }

    /// Get job status.
    pub fn get_job(&self, job_id: JobId) -> Option<Job> {
        let jobs = self.jobs.read().unwrap();
        jobs.get(&job_id).cloned()
    }

    /// Start processing a job (called by worker).
    #[instrument(skip(self))]
    pub fn start_job(&self, job_id: JobId, worker_id: &str) -> Result<Job, JobError> {
        let mut jobs = self.jobs.write().unwrap();
        let job = jobs.get_mut(&job_id).ok_or(JobError::NotFound)?;

        if job.status != JobStatus::Pending && job.status != JobStatus::Retrying {
            return Err(JobError::InvalidState(format!(
                "Cannot start job in {:?} state",
                job.status
            )));
        }

        job.status = JobStatus::Running;
        job.started_at = Some(chrono::Utc::now());
        job.attempts += 1;

        // Record attempt
        let attempt = JobAttempt {
            job_id,
            attempt_number: job.attempts,
            started_at: chrono::Utc::now(),
            ended_at: None,
            status: JobStatus::Running,
            error: None,
            worker_id: Some(worker_id.to_string()),
        };

        drop(jobs);

        {
            let mut attempts = self.attempts.write().unwrap();
            attempts.push(attempt);
        }

        let jobs = self.jobs.read().unwrap();
        Ok(jobs.get(&job_id).cloned().unwrap())
    }

    /// Complete a job successfully with outputs.
    #[instrument(skip(self, outputs))]
    pub fn complete_job(
        &self,
        job_id: JobId,
        outputs: Vec<JobOutput>,
        provenance_records: Vec<ArtifactProvenance>,
    ) -> Result<(), JobError> {
        let mut jobs = self.jobs.write().unwrap();
        let job = jobs.get_mut(&job_id).ok_or(JobError::NotFound)?;

        if job.status != JobStatus::Running {
            return Err(JobError::InvalidState(format!(
                "Cannot complete job in {:?} state",
                job.status
            )));
        }

        job.status = JobStatus::Completed;
        job.completed_at = Some(chrono::Utc::now());
        job.outputs = outputs;

        let tenant_id = job.tenant_id;
        let operation = job.operation.clone();

        drop(jobs);

        // Store provenance records
        {
            let mut prov = self.provenance.write().unwrap();
            for record in provenance_records {
                prov.insert(record.artifact_id, record);
            }
        }

        // Record usage based on operation type
        let meter = operation.meter();
        self.usage.record(tenant_id, meter, 1.0, UsageUnit::Count);

        info!(job_id = %job_id, "Job completed");

        Ok(())
    }

    /// Fail a job with an error.
    #[instrument(skip(self))]
    pub fn fail_job(&self, job_id: JobId, error: String) -> Result<(), JobError> {
        let mut jobs = self.jobs.write().unwrap();
        let job = jobs.get_mut(&job_id).ok_or(JobError::NotFound)?;

        if job.status != JobStatus::Running {
            return Err(JobError::InvalidState(format!(
                "Cannot fail job in {:?} state",
                job.status
            )));
        }

        // Check if we should retry
        if job.attempts < job.max_attempts {
            job.status = JobStatus::Retrying;
            job.error = Some(error.clone());
            warn!(job_id = %job_id, attempts = job.attempts, "Job failed, will retry");
        } else {
            job.status = JobStatus::Failed;
            job.completed_at = Some(chrono::Utc::now());
            job.error = Some(error.clone());
            warn!(job_id = %job_id, "Job failed permanently");
        }

        Ok(())
    }

    /// Cancel a job.
    pub fn cancel_job(
        &self,
        job_id: JobId,
        actor_id: platform_types::UserId,
    ) -> Result<(), JobError> {
        let mut jobs = self.jobs.write().unwrap();
        let job = jobs.get_mut(&job_id).ok_or(JobError::NotFound)?;

        if job.status == JobStatus::Completed || job.status == JobStatus::Failed {
            return Err(JobError::InvalidState(format!(
                "Cannot cancel job in {:?} state",
                job.status
            )));
        }

        let tenant_id = job.tenant_id;
        job.status = JobStatus::Cancelled;
        job.completed_at = Some(chrono::Utc::now());

        drop(jobs);

        self.audit.record(
            tenant_id,
            actor_id,
            AuditAction::JobCancelled,
            ObjectType::Job,
            job_id.to_string(),
            None,
        );

        Ok(())
    }

    /// List jobs for a case.
    pub fn list_jobs(&self, tenant_id: TenantId, case_id: CaseId) -> Vec<Job> {
        let jobs = self.jobs.read().unwrap();
        jobs.values()
            .filter(|j| j.tenant_id == tenant_id && j.case_id == case_id)
            .cloned()
            .collect()
    }

    /// Get pending jobs for processing (called by worker runner).
    pub fn get_pending_jobs(&self, limit: usize) -> Vec<Job> {
        let jobs = self.jobs.read().unwrap();
        let mut pending: Vec<_> = jobs
            .values()
            .filter(|j| j.status == JobStatus::Pending || j.status == JobStatus::Retrying)
            .cloned()
            .collect();

        // Sort by priority (highest first) then by created_at (oldest first)
        pending.sort_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.created_at.cmp(&b.created_at))
        });

        pending.into_iter().take(limit).collect()
    }

    /// Get provenance for an artifact.
    pub fn get_provenance(&self, artifact_id: ArtifactId) -> Option<ArtifactProvenance> {
        let prov = self.provenance.read().unwrap();
        prov.get(&artifact_id).cloned()
    }

    /// Get all artifacts for a case.
    pub fn list_artifacts(&self, tenant_id: TenantId, case_id: CaseId) -> Vec<ArtifactProvenance> {
        let prov = self.provenance.read().unwrap();
        prov.values()
            .filter(|p| p.tenant_id == tenant_id && p.case_id == case_id)
            .cloned()
            .collect()
    }
}

/// Result of submitting a job.
#[derive(Debug)]
pub enum SubmitResult {
    Created(JobId),
    AlreadyExists(JobId),
}

impl SubmitResult {
    pub fn job_id(&self) -> JobId {
        match self {
            Self::Created(id) | Self::AlreadyExists(id) => *id,
        }
    }

    pub fn is_new(&self) -> bool {
        matches!(self, Self::Created(_))
    }
}

/// Job service errors.
#[derive(Debug, thiserror::Error)]
pub enum JobError {
    #[error("Job not found")]
    NotFound,

    #[error("Invalid state: {0}")]
    InvalidState(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::JobInput;

    #[test]
    fn test_job_lifecycle() {
        let audit = Arc::new(AuditService::new());
        let usage = Arc::new(UsageService::new());
        let service = JobService::new(audit, usage);

        let tenant_id = TenantId::new();
        let actor_id = platform_types::UserId::new();
        let case_id = CaseId::new();

        // Submit job
        let result = service.submit_job(
            tenant_id,
            actor_id,
            case_id,
            JobOperation::OcrPdf,
            vec![JobInput {
                input_type: crate::JobInputType::ObjectHash,
                reference: "abc123".to_string(),
                metadata: None,
            }],
            JobPriority::Normal,
            Some("idem-key-1".to_string()),
        );

        assert!(result.is_new());
        let job_id = result.job_id();

        // Check pending
        let pending = service.get_pending_jobs(10);
        assert_eq!(pending.len(), 1);

        // Start job
        service.start_job(job_id, "worker-1").unwrap();
        let job = service.get_job(job_id).unwrap();
        assert_eq!(job.status, JobStatus::Running);

        // Complete job
        service.complete_job(job_id, vec![], vec![]).unwrap();
        let job = service.get_job(job_id).unwrap();
        assert_eq!(job.status, JobStatus::Completed);
    }

    #[test]
    fn test_idempotency() {
        let audit = Arc::new(AuditService::new());
        let usage = Arc::new(UsageService::new());
        let service = JobService::new(audit, usage);

        let tenant_id = TenantId::new();
        let actor_id = platform_types::UserId::new();
        let case_id = CaseId::new();

        // Submit first job
        let result1 = service.submit_job(
            tenant_id,
            actor_id,
            case_id,
            JobOperation::OcrPdf,
            vec![],
            JobPriority::Normal,
            Some("same-key".to_string()),
        );
        assert!(result1.is_new());

        // Submit duplicate with same idempotency key
        let result2 = service.submit_job(
            tenant_id,
            actor_id,
            case_id,
            JobOperation::OcrPdf,
            vec![],
            JobPriority::Normal,
            Some("same-key".to_string()),
        );
        assert!(!result2.is_new());
        assert_eq!(result1.job_id(), result2.job_id());
    }
}
