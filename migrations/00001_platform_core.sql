-- Migration 00001: Platform core tables (tenants, users, permissions, audit, usage)
-- For cloud control-plane services (Postgres)

-- Extensions
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

--------------------------------------------------------------------------------
-- Tenants
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS tenants (
    tenant_id       TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    plan            TEXT NOT NULL DEFAULT 'free',
    status          TEXT NOT NULL DEFAULT 'active',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_tenant_status CHECK (status IN ('active', 'suspended', 'deleted')),
    CONSTRAINT chk_tenant_plan CHECK (plan IN ('free', 'pro', 'enterprise'))
);

CREATE INDEX IF NOT EXISTS idx_tenants_status ON tenants (status);

--------------------------------------------------------------------------------
-- Users
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS users (
    user_id         TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    email           TEXT NOT NULL,
    display_name    TEXT NOT NULL,
    password_hash   TEXT,
    role            TEXT NOT NULL DEFAULT 'member',
    status          TEXT NOT NULL DEFAULT 'active',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_user_role CHECK (role IN ('owner', 'admin', 'member', 'viewer', 'ai')),
    CONSTRAINT chk_user_status CHECK (status IN ('active', 'suspended', 'deleted'))
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_users_tenant_email ON users (tenant_id, email);
CREATE INDEX IF NOT EXISTS idx_users_tenant ON users (tenant_id);

--------------------------------------------------------------------------------
-- Invites
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS invites (
    invite_id       TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE CASCADE,
    email           TEXT NOT NULL,
    role            TEXT NOT NULL DEFAULT 'member',
    invited_by      TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    expires_at      TIMESTAMPTZ NOT NULL,
    accepted_at     TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_invite_role CHECK (role IN ('admin', 'member', 'viewer'))
);

CREATE INDEX IF NOT EXISTS idx_invites_tenant ON invites (tenant_id);
CREATE INDEX IF NOT EXISTS idx_invites_email ON invites (email);

--------------------------------------------------------------------------------
-- Permissions (case-level RBAC, synced from local kernel or granted via API)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS permissions (
    permission_id   TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    user_id         TEXT NOT NULL REFERENCES users(user_id) ON DELETE CASCADE,
    case_id         TEXT NOT NULL,
    role            TEXT NOT NULL,
    granted_by      TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    granted_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    revoked_at      TIMESTAMPTZ,

    CONSTRAINT chk_permission_role CHECK (role IN ('owner', 'editor', 'viewer', 'ai'))
);

CREATE INDEX IF NOT EXISTS idx_permissions_tenant_case ON permissions (tenant_id, case_id);
CREATE INDEX IF NOT EXISTS idx_permissions_user ON permissions (user_id);

--------------------------------------------------------------------------------
-- Share links (time-limited external access)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS share_links (
    link_id         TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL,
    created_by      TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    access_level    TEXT NOT NULL DEFAULT 'viewer',
    expires_at      TIMESTAMPTZ NOT NULL,
    max_uses        INTEGER,
    use_count       INTEGER NOT NULL DEFAULT 0,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    revoked_at      TIMESTAMPTZ,

    CONSTRAINT chk_share_access CHECK (access_level IN ('viewer', 'commenter'))
);

CREATE INDEX IF NOT EXISTS idx_share_links_case ON share_links (tenant_id, case_id);

--------------------------------------------------------------------------------
-- Audit events (append-only platform audit log)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS audit_events (
    event_id        TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    actor_id        TEXT NOT NULL,
    actor_type      TEXT NOT NULL,
    action          TEXT NOT NULL,
    resource_type   TEXT NOT NULL,
    resource_id     TEXT NOT NULL,
    metadata        JSONB NOT NULL DEFAULT '{}',
    ip_address      INET,
    user_agent      TEXT,
    recorded_at     TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_audit_actor_type CHECK (actor_type IN ('user', 'system', 'ai', 'api_key'))
);

CREATE INDEX IF NOT EXISTS idx_audit_tenant_time ON audit_events (tenant_id, recorded_at DESC);
CREATE INDEX IF NOT EXISTS idx_audit_actor ON audit_events (actor_id);
CREATE INDEX IF NOT EXISTS idx_audit_resource ON audit_events (resource_type, resource_id);

-- Append-only rule (no updates or deletes)
CREATE OR REPLACE RULE audit_events_no_update AS
    ON UPDATE TO audit_events DO INSTEAD NOTHING;

CREATE OR REPLACE RULE audit_events_no_delete AS
    ON DELETE TO audit_events DO INSTEAD NOTHING;

--------------------------------------------------------------------------------
-- Usage records (metering for billing)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS usage_records (
    record_id       TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    user_id         TEXT REFERENCES users(user_id) ON DELETE SET NULL,
    metric          TEXT NOT NULL,
    quantity        BIGINT NOT NULL,
    unit            TEXT NOT NULL,
    metadata        JSONB NOT NULL DEFAULT '{}',
    recorded_at     TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_usage_quantity CHECK (quantity >= 0)
);

CREATE INDEX IF NOT EXISTS idx_usage_tenant_metric_time ON usage_records (tenant_id, metric, recorded_at DESC);
CREATE INDEX IF NOT EXISTS idx_usage_tenant_time ON usage_records (tenant_id, recorded_at DESC);

--------------------------------------------------------------------------------
-- API keys
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS api_keys (
    key_id          TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE CASCADE,
    user_id         TEXT REFERENCES users(user_id) ON DELETE CASCADE,
    name            TEXT NOT NULL,
    key_hash        TEXT NOT NULL,
    scopes          TEXT[] NOT NULL DEFAULT '{}',
    expires_at      TIMESTAMPTZ,
    last_used_at    TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    revoked_at      TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_api_keys_tenant ON api_keys (tenant_id);
CREATE INDEX IF NOT EXISTS idx_api_keys_user ON api_keys (user_id);

--------------------------------------------------------------------------------
-- Updated_at trigger function
--------------------------------------------------------------------------------
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER trg_tenants_updated_at
    BEFORE UPDATE ON tenants
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER trg_users_updated_at
    BEFORE UPDATE ON users
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();
