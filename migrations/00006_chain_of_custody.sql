-- Migration 00006: Chain of Custody, Legal Holds, Custodians, Evidence Tags
-- Implements NIST SP 800-86, SWGDE, EDRM compliance requirements

--------------------------------------------------------------------------------
-- Legal Holds (EDRM Phase 2-3: Identification & Preservation)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS legal_holds (
    hold_id         TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL,
    hold_name       TEXT NOT NULL,
    hold_type       TEXT NOT NULL DEFAULT 'litigation',
    description     TEXT,
    scope_notes     TEXT,
    issued_by       TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    issued_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    effective_from  TIMESTAMPTZ NOT NULL DEFAULT now(),
    released_by     TEXT REFERENCES users(user_id) ON DELETE RESTRICT,
    released_at     TIMESTAMPTZ,
    release_reason  TEXT,
    status          TEXT NOT NULL DEFAULT 'active',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_legal_hold_status CHECK (status IN ('active', 'released', 'expired', 'superseded')),
    CONSTRAINT chk_legal_hold_type CHECK (hold_type IN ('litigation', 'regulatory', 'investigation', 'audit', 'preservation'))
);

CREATE INDEX IF NOT EXISTS idx_legal_holds_tenant_case ON legal_holds (tenant_id, case_id);
CREATE INDEX IF NOT EXISTS idx_legal_holds_status ON legal_holds (tenant_id, status);

CREATE TRIGGER trg_legal_holds_updated_at
    BEFORE UPDATE ON legal_holds
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

--------------------------------------------------------------------------------
-- Custodians (EDRM: Evidence Sources / Data Custodians)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS custodians (
    custodian_id    TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL,
    legal_hold_id   TEXT REFERENCES legal_holds(hold_id) ON DELETE SET NULL,
    custodian_type  TEXT NOT NULL DEFAULT 'person',
    name            TEXT NOT NULL,
    title           TEXT,
    department      TEXT,
    organization    TEXT,
    contact_email   TEXT,
    contact_phone   TEXT,
    notes           TEXT,
    acknowledged_at TIMESTAMPTZ,
    acknowledged_by TEXT,
    status          TEXT NOT NULL DEFAULT 'pending',
    created_by      TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_custodian_type CHECK (custodian_type IN ('person', 'system', 'department', 'third_party', 'device', 'location')),
    CONSTRAINT chk_custodian_status CHECK (status IN ('pending', 'acknowledged', 'collecting', 'complete', 'released'))
);

CREATE INDEX IF NOT EXISTS idx_custodians_tenant_case ON custodians (tenant_id, case_id);
CREATE INDEX IF NOT EXISTS idx_custodians_hold ON custodians (legal_hold_id) WHERE legal_hold_id IS NOT NULL;

CREATE TRIGGER trg_custodians_updated_at
    BEFORE UPDATE ON custodians
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

--------------------------------------------------------------------------------
-- Chain of Custody Events (NIST/SWGDE: Evidence Handling Documentation)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS custody_events (
    custody_event_id TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL,
    evidence_id     TEXT NOT NULL,
    event_type      TEXT NOT NULL,
    event_subtype   TEXT,
    from_custodian  TEXT,
    to_custodian    TEXT,
    from_location   TEXT,
    to_location     TEXT,
    handler_id      TEXT REFERENCES users(user_id) ON DELETE RESTRICT,
    handler_name    TEXT NOT NULL,
    handler_title   TEXT,
    handler_org     TEXT,
    occurred_at     TIMESTAMPTZ NOT NULL,
    purpose         TEXT NOT NULL,
    method          TEXT,
    conditions      TEXT,
    notes           TEXT,
    hash_at_event   TEXT,
    signature       TEXT,
    witness_name    TEXT,
    witness_id      TEXT REFERENCES users(user_id) ON DELETE RESTRICT,
    metadata        JSONB NOT NULL DEFAULT '{}',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_custody_event_type CHECK (event_type IN (
        'intake', 'collection', 'transfer', 'examination', 'analysis',
        'storage', 'retrieval', 'copying', 'return', 'disposal', 'release'
    ))
);

CREATE INDEX IF NOT EXISTS idx_custody_events_evidence ON custody_events (tenant_id, case_id, evidence_id);
CREATE INDEX IF NOT EXISTS idx_custody_events_time ON custody_events (tenant_id, occurred_at DESC);
CREATE INDEX IF NOT EXISTS idx_custody_events_handler ON custody_events (handler_id) WHERE handler_id IS NOT NULL;

-- Append-only (chain of custody must be immutable)
CREATE OR REPLACE RULE custody_events_no_update AS
    ON UPDATE TO custody_events DO INSTEAD NOTHING;

CREATE OR REPLACE RULE custody_events_no_delete AS
    ON DELETE TO custody_events DO INSTEAD NOTHING;

--------------------------------------------------------------------------------
-- Evidence Tags (EDRM Phase 6: Review - Privilege, Relevance, etc.)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS evidence_tags (
    tag_id          TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL,
    evidence_id     TEXT NOT NULL,
    tag_category    TEXT NOT NULL,
    tag_value       TEXT NOT NULL,
    confidence      REAL,
    applied_by      TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    applied_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    reviewed_by     TEXT REFERENCES users(user_id) ON DELETE RESTRICT,
    reviewed_at     TIMESTAMPTZ,
    notes           TEXT,
    metadata        JSONB NOT NULL DEFAULT '{}',

    CONSTRAINT chk_tag_category CHECK (tag_category IN (
        'privilege', 'relevance', 'confidentiality', 'responsiveness',
        'issue', 'hot', 'key', 'duplicate', 'foreign_language', 'redact', 'custom'
    )),
    CONSTRAINT chk_tag_confidence CHECK (confidence IS NULL OR (confidence >= 0 AND confidence <= 1))
);

CREATE INDEX IF NOT EXISTS idx_evidence_tags_evidence ON evidence_tags (tenant_id, case_id, evidence_id);
CREATE INDEX IF NOT EXISTS idx_evidence_tags_category ON evidence_tags (tenant_id, tag_category);
CREATE UNIQUE INDEX IF NOT EXISTS idx_evidence_tags_unique ON evidence_tags (evidence_id, tag_category, tag_value);

--------------------------------------------------------------------------------
-- Evidence Integrity Verifications (Hash verification log)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS integrity_verifications (
    verification_id TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL,
    evidence_id     TEXT NOT NULL,
    verified_by     TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    verified_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    expected_hash   TEXT NOT NULL,
    actual_hash     TEXT NOT NULL,
    hash_algorithm  TEXT NOT NULL DEFAULT 'blake3',
    is_valid        BOOLEAN NOT NULL,
    verification_method TEXT NOT NULL DEFAULT 'automatic',
    notes           TEXT,
    metadata        JSONB NOT NULL DEFAULT '{}',

    CONSTRAINT chk_verification_method CHECK (verification_method IN ('automatic', 'manual', 'scheduled', 'export'))
);

CREATE INDEX IF NOT EXISTS idx_integrity_verifications_evidence ON integrity_verifications (tenant_id, case_id, evidence_id);
CREATE INDEX IF NOT EXISTS idx_integrity_verifications_time ON integrity_verifications (tenant_id, verified_at DESC);

-- Append-only
CREATE OR REPLACE RULE integrity_verifications_no_update AS
    ON UPDATE TO integrity_verifications DO INSTEAD NOTHING;

CREATE OR REPLACE RULE integrity_verifications_no_delete AS
    ON DELETE TO integrity_verifications DO INSTEAD NOTHING;

--------------------------------------------------------------------------------
-- Evidence Review Queue (EDRM Phase 6: Review workflow)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS review_assignments (
    assignment_id   TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL,
    evidence_id     TEXT NOT NULL,
    assigned_to     TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    assigned_by     TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    assigned_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    priority        INTEGER NOT NULL DEFAULT 0,
    due_date        TIMESTAMPTZ,
    review_type     TEXT NOT NULL DEFAULT 'first_pass',
    status          TEXT NOT NULL DEFAULT 'pending',
    started_at      TIMESTAMPTZ,
    completed_at    TIMESTAMPTZ,
    time_spent_sec  INTEGER,
    notes           TEXT,

    CONSTRAINT chk_review_status CHECK (status IN ('pending', 'in_progress', 'completed', 'skipped', 'escalated')),
    CONSTRAINT chk_review_type CHECK (review_type IN ('first_pass', 'second_pass', 'qc', 'privilege', 'final'))
);

CREATE INDEX IF NOT EXISTS idx_review_assignments_assignee ON review_assignments (assigned_to, status);
CREATE INDEX IF NOT EXISTS idx_review_assignments_evidence ON review_assignments (tenant_id, case_id, evidence_id);

--------------------------------------------------------------------------------
-- Bates Numbers (Legal document identification)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS bates_numbers (
    bates_id        TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL,
    evidence_id     TEXT NOT NULL,
    bates_prefix    TEXT NOT NULL,
    bates_start     INTEGER NOT NULL,
    bates_end       INTEGER NOT NULL,
    page_count      INTEGER NOT NULL DEFAULT 1,
    assigned_by     TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    assigned_at     TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT chk_bates_range CHECK (bates_end >= bates_start)
);

CREATE INDEX IF NOT EXISTS idx_bates_numbers_evidence ON bates_numbers (tenant_id, case_id, evidence_id);
CREATE UNIQUE INDEX IF NOT EXISTS idx_bates_numbers_unique ON bates_numbers (tenant_id, case_id, bates_prefix, bates_start);

--------------------------------------------------------------------------------
-- Production Sets (EDRM Phase 8: Production packaging)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS production_sets (
    production_id   TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL,
    production_name TEXT NOT NULL,
    description     TEXT,
    recipient       TEXT,
    format          TEXT NOT NULL DEFAULT 'native',
    status          TEXT NOT NULL DEFAULT 'draft',
    created_by      TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    finalized_by    TEXT REFERENCES users(user_id) ON DELETE RESTRICT,
    finalized_at    TIMESTAMPTZ,
    delivered_at    TIMESTAMPTZ,
    volume_count    INTEGER NOT NULL DEFAULT 0,
    file_count      INTEGER NOT NULL DEFAULT 0,
    total_size      BIGINT NOT NULL DEFAULT 0,
    notes           TEXT,

    CONSTRAINT chk_production_status CHECK (status IN ('draft', 'review', 'approved', 'finalized', 'delivered')),
    CONSTRAINT chk_production_format CHECK (format IN ('native', 'pdf', 'tiff', 'load_file', 'concordance', 'relativity'))
);

CREATE INDEX IF NOT EXISTS idx_production_sets_case ON production_sets (tenant_id, case_id);

--------------------------------------------------------------------------------
-- Production Items (Evidence included in productions)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS production_items (
    item_id         TEXT PRIMARY KEY,
    production_id   TEXT NOT NULL REFERENCES production_sets(production_id) ON DELETE CASCADE,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    evidence_id     TEXT NOT NULL,
    bates_id        TEXT REFERENCES bates_numbers(bates_id) ON DELETE SET NULL,
    include_native  BOOLEAN NOT NULL DEFAULT true,
    include_text    BOOLEAN NOT NULL DEFAULT true,
    redaction_applied BOOLEAN NOT NULL DEFAULT false,
    added_by        TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    added_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS idx_production_items_production ON production_items (production_id);
CREATE INDEX IF NOT EXISTS idx_production_items_evidence ON production_items (tenant_id, evidence_id);

--------------------------------------------------------------------------------
-- Redactions (PII/sensitive data masking)
--------------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS redactions (
    redaction_id    TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL REFERENCES tenants(tenant_id) ON DELETE RESTRICT,
    case_id         TEXT NOT NULL,
    evidence_id     TEXT NOT NULL,
    redaction_type  TEXT NOT NULL,
    reason          TEXT NOT NULL,
    coordinates     JSONB,
    text_ranges     JSONB,
    applied_by      TEXT NOT NULL REFERENCES users(user_id) ON DELETE RESTRICT,
    applied_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    approved_by     TEXT REFERENCES users(user_id) ON DELETE RESTRICT,
    approved_at     TIMESTAMPTZ,
    status          TEXT NOT NULL DEFAULT 'pending',

    CONSTRAINT chk_redaction_type CHECK (redaction_type IN ('pii', 'privileged', 'confidential', 'trade_secret', 'minor', 'witness_protection', 'other')),
    CONSTRAINT chk_redaction_status CHECK (status IN ('pending', 'approved', 'rejected', 'applied'))
);

CREATE INDEX IF NOT EXISTS idx_redactions_evidence ON redactions (tenant_id, case_id, evidence_id);
CREATE INDEX IF NOT EXISTS idx_redactions_status ON redactions (tenant_id, status);
