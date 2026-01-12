-- Migration 00005: Case sync tables (cloud replicas of local kernel data)
-- For case-viewer and sharing services (Postgres)
-- These tables mirror the local SQLite kernel schema for cloud access/sharing

--------------------------------------------------------------------------------
-- Synced cases (registry synced from local kernels)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS synced_cases (
    case_id         TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    title           TEXT NOT NULL,
    category        TEXT NOT NULL,
    status          TEXT NOT NULL,
    owner_user_id   TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    source_device_id TEXT NOT NULL,
    chain_head_hash TEXT,
    event_count     INTEGER NOT NULL DEFAULT 0,
    object_count    INTEGER NOT NULL DEFAULT 0,
    last_event_at   TIMESTAMPTZ,
    last_synced_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at      TIMESTAMPTZ NOT NULL,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_synced_cases_tenant ON synced_cases (tenant_id);
CREATE INDEX IF NOT EXISTS idx_synced_cases_owner ON synced_cases (owner_user_id);

CREATE TRIGGER trg_synced_cases_updated_at
    BEFORE UPDATE ON synced_cases
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

--------------------------------------------------------------------------------
-- Synced events (event log replicas for cloud viewing)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS synced_events (
    event_id        TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL REFERENCES synced_cases(case_id) ON DELETE CASCADE,
    actor_id        TEXT NOT NULL,
    actor_type      TEXT NOT NULL,
    device_id       TEXT NOT NULL,
    event_type      TEXT NOT NULL,
    payload         JSONB NOT NULL,
    payload_schema_version INTEGER NOT NULL,
    recorded_at     TIMESTAMPTZ NOT NULL,
    prev_event_hash TEXT,
    event_hash      TEXT NOT NULL,
    chain_head_hash TEXT NOT NULL,
    signature       TEXT,
    synced_at       TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_synced_actor_type CHECK (actor_type IN ('human', 'system', 'ai'))
);

CREATE INDEX IF NOT EXISTS idx_synced_events_case ON synced_events (case_id, recorded_at);
CREATE INDEX IF NOT EXISTS idx_synced_events_type ON synced_events (case_id, event_type);

--------------------------------------------------------------------------------
-- Synced objects (object metadata for cloud viewing)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS synced_objects (
    object_id       TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL REFERENCES synced_cases(case_id) ON DELETE CASCADE,
    kind            TEXT NOT NULL,
    canonical_name  TEXT NOT NULL,
    content_hash    TEXT NOT NULL,
    mime_type       TEXT NOT NULL,
    byte_size       BIGINT NOT NULL,
    source_event_id TEXT NOT NULL,
    recorded_at     TIMESTAMPTZ NOT NULL,
    cloud_storage_path TEXT,
    synced_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_synced_objects_case ON synced_objects (case_id);
CREATE INDEX IF NOT EXISTS idx_synced_objects_hash ON synced_objects (content_hash);

--------------------------------------------------------------------------------
-- Synced versions (version checkpoints)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS synced_versions (
    version_id      TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL REFERENCES synced_cases(case_id) ON DELETE CASCADE,
    parent_version_id TEXT,
    source_event_id TEXT NOT NULL,
    snapshot_hash   TEXT NOT NULL,
    chain_head_hash TEXT NOT NULL,
    purpose         TEXT NOT NULL,
    message         TEXT NOT NULL,
    recorded_at     TIMESTAMPTZ NOT NULL,
    author_id       TEXT NOT NULL,
    signature       TEXT,
    synced_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_synced_versions_case ON synced_versions (case_id, recorded_at);

--------------------------------------------------------------------------------
-- Synced exports (export pack metadata)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS synced_exports (
    export_id       TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL REFERENCES synced_cases(case_id) ON DELETE CASCADE,
    version_id      TEXT NOT NULL,
    export_profile  TEXT NOT NULL,
    seal_hash       TEXT NOT NULL,
    source_event_id TEXT NOT NULL,
    recorded_at     TIMESTAMPTZ NOT NULL,
    actor_id        TEXT NOT NULL,
    cloud_storage_path TEXT,
    synced_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_synced_exports_case ON synced_exports (case_id);

--------------------------------------------------------------------------------
-- Synced releases (release/handoff records)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS synced_releases (
    release_id      TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL REFERENCES synced_cases(case_id) ON DELETE CASCADE,
    version_id      TEXT NOT NULL,
    export_id       TEXT,
    export_seal     TEXT NOT NULL,
    recipient       TEXT NOT NULL,
    method          TEXT NOT NULL,
    reference       TEXT,
    source_event_id TEXT NOT NULL,
    recorded_at     TIMESTAMPTZ NOT NULL,
    actor_id        TEXT NOT NULL,
    synced_at       TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_synced_releases_case ON synced_releases (case_id);

--------------------------------------------------------------------------------
-- Sync status (per-case sync tracking)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS sync_status (
    case_id         TEXT PRIMARY KEY REFERENCES synced_cases(case_id) ON DELETE CASCADE,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    last_event_id   TEXT,
    last_event_hash TEXT,
    sync_state      TEXT NOT NULL DEFAULT 'pending',
    last_sync_at    TIMESTAMPTZ,
    next_sync_at    TIMESTAMPTZ,
    error           TEXT,
    retry_count     INTEGER NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_sync_state CHECK (sync_state IN ('pending', 'syncing', 'synced', 'failed', 'paused'))
);

CREATE INDEX IF NOT EXISTS idx_sync_status_state ON sync_status (sync_state, next_sync_at);

CREATE TRIGGER trg_sync_status_updated_at
    BEFORE UPDATE ON sync_status
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
