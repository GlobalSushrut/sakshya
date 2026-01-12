-- Migration 00002: Workflows and approvals (durable workflow engine + HITL)
-- For workflow-api and approval handling (Postgres)

--------------------------------------------------------------------------------
-- Workflows (definitions)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS workflows (
    workflow_id     TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    name            TEXT NOT NULL,
    description     TEXT,
    definition      JSONB NOT NULL,
    version         INTEGER NOT NULL DEFAULT 1,
    status          TEXT NOT NULL DEFAULT 'active',
    created_by      TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_workflow_status CHECK (status IN ('active', 'archived', 'draft'))
);

CREATE INDEX IF NOT EXISTS idx_workflows_tenant ON workflows (tenant_id);
CREATE INDEX IF NOT EXISTS idx_workflows_tenant_status ON workflows (tenant_id, status);

CREATE TRIGGER trg_workflows_updated_at
    BEFORE UPDATE ON workflows
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

--------------------------------------------------------------------------------
-- Workflow runs (instances)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS workflow_runs (
    run_id          TEXT PRIMARY KEY,
    workflow_id     TEXT NOT NULL REFERENCES workflows(workflow_id) ON DELETE RESTRICT,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT,
    trigger_type    TEXT NOT NULL,
    trigger_data    JSONB NOT NULL DEFAULT '{}',
    status          TEXT NOT NULL DEFAULT 'pending',
    started_at      TIMESTAMPTZ,
    completed_at    TIMESTAMPTZ,
    error           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_run_status CHECK (status IN ('pending', 'running', 'waiting_approval', 'completed', 'failed', 'cancelled')),
    CONSTRAINT chk_run_trigger CHECK (trigger_type IN ('manual', 'event', 'schedule', 'api'))
);

CREATE INDEX IF NOT EXISTS idx_workflow_runs_workflow ON workflow_runs (workflow_id);
CREATE INDEX IF NOT EXISTS idx_workflow_runs_tenant ON workflow_runs (tenant_id);
CREATE INDEX IF NOT EXISTS idx_workflow_runs_case ON workflow_runs (case_id) WHERE case_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_workflow_runs_status ON workflow_runs (tenant_id, status);

--------------------------------------------------------------------------------
-- Workflow steps (execution log)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS workflow_steps (
    step_id         TEXT PRIMARY KEY,
    run_id          TEXT NOT NULL REFERENCES workflow_runs(run_id) ON DELETE CASCADE,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    step_name       TEXT NOT NULL,
    step_type       TEXT NOT NULL,
    input_data      JSONB NOT NULL DEFAULT '{}',
    output_data     JSONB,
    status          TEXT NOT NULL DEFAULT 'pending',
    started_at      TIMESTAMPTZ,
    completed_at    TIMESTAMPTZ,
    error           TEXT,
    retry_count     INTEGER NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_step_status CHECK (status IN ('pending', 'running', 'waiting_approval', 'completed', 'failed', 'skipped')),
    CONSTRAINT chk_step_type CHECK (step_type IN ('action', 'condition', 'approval', 'ai_task', 'wait', 'parallel', 'loop'))
);

CREATE INDEX IF NOT EXISTS idx_workflow_steps_run ON workflow_steps (run_id);
CREATE INDEX IF NOT EXISTS idx_workflow_steps_status ON workflow_steps (tenant_id, status);

--------------------------------------------------------------------------------
-- Approvals (HITL decisions)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS approvals (
    approval_id     TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    run_id          TEXT REFERENCES workflow_runs(run_id) ON DELETE SET NULL,
    step_id         TEXT REFERENCES workflow_steps(step_id) ON DELETE SET NULL,
    agent_run_id    TEXT,
    case_id         TEXT,
    approval_type   TEXT NOT NULL,
    title           TEXT NOT NULL,
    description     TEXT,
    context         JSONB NOT NULL DEFAULT '{}',
    required_role   TEXT NOT NULL DEFAULT 'editor',
    status          TEXT NOT NULL DEFAULT 'pending',
    decision        TEXT,
    decided_by      TEXT REFERENCES users(user_id) ON DELETE RESTRICT,
    decided_at      TIMESTAMPTZ,
    comment         TEXT,
    expires_at      TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_approval_status CHECK (status IN ('pending', 'approved', 'rejected', 'expired', 'cancelled')),
    CONSTRAINT chk_approval_type CHECK (approval_type IN ('ai_proposal', 'workflow_gate', 'release', 'permission_change', 'key_rotation', 'redaction')),
    CONSTRAINT chk_approval_decision CHECK (decision IS NULL OR decision IN ('approve', 'reject', 'request_changes'))
);

CREATE INDEX IF NOT EXISTS idx_approvals_tenant_status ON approvals (tenant_id, status);
CREATE INDEX IF NOT EXISTS idx_approvals_case ON approvals (case_id) WHERE case_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_approvals_run ON approvals (run_id) WHERE run_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_approvals_agent_run ON approvals (agent_run_id) WHERE agent_run_id IS NOT NULL;

--------------------------------------------------------------------------------
-- Approval audit (append-only log of all approval decisions)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS approval_audit (
    audit_id        TEXT PRIMARY KEY,
    approval_id     TEXT NOT NULL REFERENCES approvals(approval_id) ON DELETE RESTRICT,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    action          TEXT NOT NULL,
    actor_id        TEXT NOT NULL,
    actor_type      TEXT NOT NULL,
    previous_status TEXT,
    new_status      TEXT NOT NULL,
    comment         TEXT,
    metadata        JSONB NOT NULL DEFAULT '{}',
    recorded_at     TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_approval_audit_action CHECK (action IN ('created', 'approved', 'rejected', 'expired', 'cancelled', 'reassigned')),
    CONSTRAINT chk_approval_audit_actor CHECK (actor_type IN ('user', 'system', 'ai'))
);

CREATE INDEX IF NOT EXISTS idx_approval_audit_approval ON approval_audit (approval_id);
CREATE INDEX IF NOT EXISTS idx_approval_audit_tenant_time ON approval_audit (tenant_id, recorded_at DESC);

-- Append-only rules
CREATE OR REPLACE RULE approval_audit_no_update AS
    ON UPDATE TO approval_audit DO INSTEAD NOTHING;

CREATE OR REPLACE RULE approval_audit_no_delete AS
    ON DELETE TO approval_audit DO INSTEAD NOTHING;
