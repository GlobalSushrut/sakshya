-- Migration 00003: AI agents and memory (agent runs, tool calls, memory indexes, citations)
-- For agents-api and memory-api (Postgres)

--------------------------------------------------------------------------------
-- Agent runs (AI task executions)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS agent_runs (
    run_id          TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT,
    workflow_run_id TEXT REFERENCES workflow_runs(run_id) ON DELETE SET NULL,
    agent_type      TEXT NOT NULL,
    task            TEXT NOT NULL,
    input_data      JSONB NOT NULL DEFAULT '{}',
    output_data     JSONB,
    status          TEXT NOT NULL DEFAULT 'pending',
    risk_level      TEXT NOT NULL DEFAULT 'low',
    approval_status TEXT NOT NULL DEFAULT 'not_required',
    model_id        TEXT,
    prompt_tokens   INTEGER,
    completion_tokens INTEGER,
    started_at      TIMESTAMPTZ,
    completed_at    TIMESTAMPTZ,
    error           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_agent_status CHECK (status IN ('pending', 'running', 'waiting_approval', 'completed', 'failed', 'cancelled')),
    CONSTRAINT chk_agent_risk CHECK (risk_level IN ('low', 'medium', 'high', 'critical')),
    CONSTRAINT chk_agent_approval CHECK (approval_status IN ('not_required', 'pending', 'approved', 'rejected'))
);

CREATE INDEX IF NOT EXISTS idx_agent_runs_tenant ON agent_runs (tenant_id);
CREATE INDEX IF NOT EXISTS idx_agent_runs_case ON agent_runs (case_id) WHERE case_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_agent_runs_status ON agent_runs (tenant_id, status);
CREATE INDEX IF NOT EXISTS idx_agent_runs_approval ON agent_runs (tenant_id, approval_status) WHERE approval_status = 'pending';

--------------------------------------------------------------------------------
-- Agent steps (reasoning trace)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS agent_steps (
    step_id         TEXT PRIMARY KEY,
    run_id          TEXT NOT NULL REFERENCES agent_runs(run_id) ON DELETE CASCADE,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    step_number     INTEGER NOT NULL,
    step_type       TEXT NOT NULL,
    content         JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_step_type CHECK (step_type IN ('thought', 'action', 'observation', 'tool_call', 'tool_result', 'output'))
);

CREATE INDEX IF NOT EXISTS idx_agent_steps_run ON agent_steps (run_id, step_number);

--------------------------------------------------------------------------------
-- Tool calls (external tool invocations by agents)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS tool_calls (
    call_id         TEXT PRIMARY KEY,
    run_id          TEXT NOT NULL REFERENCES agent_runs(run_id) ON DELETE CASCADE,
    step_id         TEXT REFERENCES agent_steps(step_id) ON DELETE SET NULL,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    tool_name       TEXT NOT NULL,
    input_data      JSONB NOT NULL DEFAULT '{}',
    output_data     JSONB,
    status          TEXT NOT NULL DEFAULT 'pending',
    duration_ms     INTEGER,
    error           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_tool_status CHECK (status IN ('pending', 'running', 'completed', 'failed'))
);

CREATE INDEX IF NOT EXISTS idx_tool_calls_run ON tool_calls (run_id);
CREATE INDEX IF NOT EXISTS idx_tool_calls_tool ON tool_calls (tool_name);

--------------------------------------------------------------------------------
-- Agent feedback (human feedback on agent outputs)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS agent_feedback (
    feedback_id     TEXT PRIMARY KEY,
    run_id          TEXT NOT NULL REFERENCES agent_runs(run_id) ON DELETE CASCADE,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    user_id         TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    rating          TEXT NOT NULL,
    comment         TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_feedback_rating CHECK (rating IN ('positive', 'negative', 'neutral'))
);

CREATE INDEX IF NOT EXISTS idx_agent_feedback_run ON agent_feedback (run_id);

--------------------------------------------------------------------------------
-- Memory indexes (vector/semantic search indexes)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS memory_indexes (
    index_id        TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT,
    name            TEXT NOT NULL,
    description     TEXT,
    embedding_model TEXT NOT NULL,
    chunk_size      INTEGER NOT NULL DEFAULT 512,
    chunk_overlap   INTEGER NOT NULL DEFAULT 64,
    status          TEXT NOT NULL DEFAULT 'active',
    document_count  INTEGER NOT NULL DEFAULT 0,
    chunk_count     INTEGER NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_index_status CHECK (status IN ('active', 'building', 'failed', 'archived'))
);

CREATE INDEX IF NOT EXISTS idx_memory_indexes_tenant ON memory_indexes (tenant_id);
CREATE INDEX IF NOT EXISTS idx_memory_indexes_case ON memory_indexes (case_id) WHERE case_id IS NOT NULL;

CREATE TRIGGER trg_memory_indexes_updated_at
    BEFORE UPDATE ON memory_indexes
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

--------------------------------------------------------------------------------
-- Memory documents (source documents for indexing)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS memory_documents (
    document_id     TEXT PRIMARY KEY,
    index_id        TEXT NOT NULL REFERENCES memory_indexes(index_id) ON DELETE CASCADE,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    source_type     TEXT NOT NULL,
    source_id       TEXT,
    title           TEXT NOT NULL,
    content         TEXT NOT NULL,
    metadata        JSONB NOT NULL DEFAULT '{}',
    content_hash    TEXT NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_doc_source CHECK (source_type IN ('case_event', 'object', 'note', 'external', 'upload'))
);

CREATE INDEX IF NOT EXISTS idx_memory_docs_index ON memory_documents (index_id);
CREATE INDEX IF NOT EXISTS idx_memory_docs_source ON memory_documents (source_type, source_id);

--------------------------------------------------------------------------------
-- Memory chunks (indexed text chunks with embeddings)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS memory_chunks (
    chunk_id        TEXT PRIMARY KEY,
    document_id     TEXT NOT NULL REFERENCES memory_documents(document_id) ON DELETE CASCADE,
    index_id        TEXT NOT NULL REFERENCES memory_indexes(index_id) ON DELETE CASCADE,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    chunk_number    INTEGER NOT NULL,
    content         TEXT NOT NULL,
    embedding       BYTEA,
    token_count     INTEGER NOT NULL,
    metadata        JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_memory_chunks_doc ON memory_chunks (document_id, chunk_number);
CREATE INDEX IF NOT EXISTS idx_memory_chunks_index ON memory_chunks (index_id);

--------------------------------------------------------------------------------
-- Citations (claim-level references from AI outputs to evidence)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS citations (
    citation_id     TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    run_id          TEXT REFERENCES agent_runs(run_id) ON DELETE SET NULL,
    case_id         TEXT,
    claim_text      TEXT NOT NULL,
    source_type     TEXT NOT NULL,
    source_id       TEXT NOT NULL,
    source_title    TEXT,
    excerpt         TEXT NOT NULL,
    excerpt_start   INTEGER,
    excerpt_end     INTEGER,
    confidence      REAL,
    verified        BOOLEAN NOT NULL DEFAULT FALSE,
    verified_by     TEXT REFERENCES users(user_id) ON DELETE SET NULL,
    verified_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_citation_source CHECK (source_type IN ('event', 'object', 'chunk', 'external')),
    CONSTRAINT chk_citation_confidence CHECK (confidence IS NULL OR (confidence >= 0 AND confidence <= 1))
);

CREATE INDEX IF NOT EXISTS idx_citations_run ON citations (run_id) WHERE run_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_citations_case ON citations (case_id) WHERE case_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_citations_source ON citations (source_type, source_id);

--------------------------------------------------------------------------------
-- Provenance links (derived-from relationships for lineage tracking)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS provenance_links (
    link_id         TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    source_type     TEXT NOT NULL,
    source_id       TEXT NOT NULL,
    target_type     TEXT NOT NULL,
    target_id       TEXT NOT NULL,
    relationship    TEXT NOT NULL,
    metadata        JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_prov_source CHECK (source_type IN ('event', 'object', 'agent_run', 'export', 'citation')),
    CONSTRAINT chk_prov_target CHECK (target_type IN ('event', 'object', 'agent_run', 'export', 'citation')),
    CONSTRAINT chk_prov_rel CHECK (relationship IN ('derived_from', 'used_in', 'referenced_by', 'approved_by', 'created_by'))
);

CREATE INDEX IF NOT EXISTS idx_provenance_source ON provenance_links (source_type, source_id);
CREATE INDEX IF NOT EXISTS idx_provenance_target ON provenance_links (target_type, target_id);
