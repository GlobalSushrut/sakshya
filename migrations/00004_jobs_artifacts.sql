-- Migration 00004: Jobs and artifacts (background job processing + artifact provenance)
-- For job-api (Postgres)

--------------------------------------------------------------------------------
-- Jobs (background task queue)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS jobs (
    job_id          TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT,
    job_type        TEXT NOT NULL,
    priority        INTEGER NOT NULL DEFAULT 0,
    input_data      JSONB NOT NULL DEFAULT '{}',
    output_data     JSONB,
    status          TEXT NOT NULL DEFAULT 'pending',
    progress        INTEGER NOT NULL DEFAULT 0,
    worker_id       TEXT,
    max_retries     INTEGER NOT NULL DEFAULT 3,
    retry_count     INTEGER NOT NULL DEFAULT 0,
    scheduled_at    TIMESTAMPTZ,
    started_at      TIMESTAMPTZ,
    completed_at    TIMESTAMPTZ,
    error           TEXT,
    created_by      TEXT REFERENCES users(user_id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_job_status CHECK (status IN ('pending', 'scheduled', 'running', 'completed', 'failed', 'cancelled')),
    CONSTRAINT chk_job_progress CHECK (progress >= 0 AND progress <= 100)
);

CREATE INDEX IF NOT EXISTS idx_jobs_tenant ON jobs (tenant_id);
CREATE INDEX IF NOT EXISTS idx_jobs_status ON jobs (status, priority DESC, created_at);
CREATE INDEX IF NOT EXISTS idx_jobs_case ON jobs (case_id) WHERE case_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_jobs_worker ON jobs (worker_id) WHERE worker_id IS NOT NULL;

--------------------------------------------------------------------------------
-- Job logs (execution log entries)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS job_logs (
    log_id          TEXT PRIMARY KEY,
    job_id          TEXT NOT NULL REFERENCES jobs(job_id) ON DELETE CASCADE,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    level           TEXT NOT NULL DEFAULT 'info',
    message         TEXT NOT NULL,
    metadata        JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_log_level CHECK (level IN ('debug', 'info', 'warn', 'error'))
);

CREATE INDEX IF NOT EXISTS idx_job_logs_job ON job_logs (job_id, created_at);

--------------------------------------------------------------------------------
-- Artifacts (job outputs with provenance)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS artifacts (
    artifact_id     TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    job_id          TEXT REFERENCES jobs(job_id) ON DELETE SET NULL,
    case_id         TEXT,
    artifact_type   TEXT NOT NULL,
    name            TEXT NOT NULL,
    mime_type       TEXT NOT NULL,
    byte_size       BIGINT NOT NULL,
    content_hash    TEXT NOT NULL,
    storage_path    TEXT NOT NULL,
    metadata        JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_artifact_size CHECK (byte_size >= 0)
);

CREATE INDEX IF NOT EXISTS idx_artifacts_job ON artifacts (job_id) WHERE job_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_artifacts_case ON artifacts (case_id) WHERE case_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_artifacts_hash ON artifacts (content_hash);

--------------------------------------------------------------------------------
-- Artifact provenance (input/output relationships)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS artifact_provenance (
    provenance_id   TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    artifact_id     TEXT NOT NULL REFERENCES artifacts(artifact_id) ON DELETE CASCADE,
    source_type     TEXT NOT NULL,
    source_id       TEXT NOT NULL,
    relationship    TEXT NOT NULL,
    metadata        JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_prov_source_type CHECK (source_type IN ('artifact', 'object', 'event', 'job', 'agent_run')),
    CONSTRAINT chk_prov_relationship CHECK (relationship IN ('derived_from', 'input_to', 'output_of'))
);

CREATE INDEX IF NOT EXISTS idx_artifact_prov_artifact ON artifact_provenance (artifact_id);
CREATE INDEX IF NOT EXISTS idx_artifact_prov_source ON artifact_provenance (source_type, source_id);
