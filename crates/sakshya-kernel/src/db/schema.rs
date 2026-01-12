//! SQLite schema initialization and migrations.

use crate::error::KernelResult;
use rusqlite::Connection;

pub const SCHEMA_VERSION: i32 = 2;

/// Initialize the database schema.
pub fn initialize(conn: &Connection) -> KernelResult<()> {
    let version = get_schema_version(conn)?;

    if version == 0 {
        create_schema(conn)?;
    } else if version < SCHEMA_VERSION {
        migrate_schema(conn, version)?;
    }

    Ok(())
}

fn get_schema_version(conn: &Connection) -> KernelResult<i32> {
    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='schema_info')",
        [],
        |row| row.get(0),
    )?;

    if !exists {
        return Ok(0);
    }

    let version: i32 = conn.query_row("SELECT schema_version FROM schema_info", [], |row| {
        row.get(0)
    })?;
    Ok(version)
}

fn create_schema(conn: &Connection) -> KernelResult<()> {
    conn.execute_batch(SCHEMA_DDL)?;
    conn.execute(
        "INSERT INTO schema_info (schema_version) VALUES (?)",
        [SCHEMA_VERSION],
    )?;
    Ok(())
}

fn migrate_schema(conn: &Connection, from_version: i32) -> KernelResult<()> {
    if from_version < 2 {
        conn.execute_batch(
            r#"
            ALTER TABLE objects ADD COLUMN folder_path TEXT;
            ALTER TABLE objects ADD COLUMN occurred_at TEXT;
            "#,
        )?;
    }

    conn.execute(
        "UPDATE schema_info SET schema_version = ?",
        [SCHEMA_VERSION],
    )?;
    Ok(())
}

const SCHEMA_DDL: &str = r#"
-- Schema info
CREATE TABLE IF NOT EXISTS schema_info (
    schema_version INTEGER NOT NULL
);

-- Actors (identity)
CREATE TABLE IF NOT EXISTS actors (
    actor_id      TEXT PRIMARY KEY,
    tenant_id     TEXT NOT NULL,
    kind          TEXT NOT NULL,
    display_name  TEXT NOT NULL,
    created_at    TEXT NOT NULL,
    CHECK (kind IN ('human','system','ai'))
) STRICT;

CREATE INDEX IF NOT EXISTS idx_actors_tenant ON actors (tenant_id);

-- Devices
CREATE TABLE IF NOT EXISTS devices (
    device_id     TEXT PRIMARY KEY,
    tenant_id     TEXT NOT NULL,
    label         TEXT NOT NULL,
    created_at    TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS idx_devices_tenant ON devices (tenant_id);

-- Signing keys
CREATE TABLE IF NOT EXISTS signing_keys (
    signing_key_id TEXT PRIMARY KEY,
    tenant_id      TEXT NOT NULL,
    actor_id       TEXT NOT NULL,
    device_id      TEXT NOT NULL,
    public_key     BLOB NOT NULL,
    created_at     TEXT NOT NULL,
    revoked_at     TEXT,
    FOREIGN KEY (actor_id) REFERENCES actors(actor_id) ON DELETE RESTRICT,
    FOREIGN KEY (device_id) REFERENCES devices(device_id) ON DELETE RESTRICT,
    CHECK (length(public_key) = 32)
) STRICT;

-- Cases (registry)
CREATE TABLE IF NOT EXISTS cases (
    case_id           TEXT PRIMARY KEY,
    tenant_id         TEXT NOT NULL,
    title             TEXT NOT NULL,
    category          TEXT NOT NULL,
    status            TEXT NOT NULL,
    created_at        TEXT NOT NULL,
    created_by        TEXT NOT NULL,
    created_device_id TEXT NOT NULL,
    FOREIGN KEY (created_by) REFERENCES actors(actor_id) ON DELETE RESTRICT,
    FOREIGN KEY (created_device_id) REFERENCES devices(device_id) ON DELETE RESTRICT
) STRICT;

CREATE INDEX IF NOT EXISTS idx_cases_tenant_created ON cases (tenant_id, created_at);

-- Case event log (append-only truth)
CREATE TABLE IF NOT EXISTS case_event_log (
    event_id               TEXT PRIMARY KEY,
    tenant_id              TEXT NOT NULL,
    case_id                TEXT NOT NULL,
    actor_id               TEXT NOT NULL,
    device_id              TEXT NOT NULL,
    event_type             TEXT NOT NULL,
    payload_json           TEXT NOT NULL,
    payload_schema_version INTEGER NOT NULL,
    recorded_at            TEXT NOT NULL,
    prev_event_hash        BLOB,
    event_hash             BLOB NOT NULL,
    chain_head_hash        BLOB NOT NULL,
    signing_key_id         TEXT,
    signature              BLOB,
    FOREIGN KEY (case_id) REFERENCES cases(case_id) ON DELETE RESTRICT,
    FOREIGN KEY (actor_id) REFERENCES actors(actor_id) ON DELETE RESTRICT,
    FOREIGN KEY (device_id) REFERENCES devices(device_id) ON DELETE RESTRICT,
    FOREIGN KEY (signing_key_id) REFERENCES signing_keys(signing_key_id) ON DELETE RESTRICT,
    CHECK (payload_schema_version >= 1),
    CHECK (json_valid(payload_json)),
    CHECK (length(event_hash) = 32),
    CHECK (length(chain_head_hash) = 32),
    CHECK (prev_event_hash IS NULL OR length(prev_event_hash) = 32),
    CHECK (signature IS NULL OR length(signature) = 64),
    CHECK (
        event_type IN (
            'CaseCreated','CaseRenamed','StatusChanged',
            'NoteAdded','NoteCorrected',
            'ObjectAdded','ObjectReplaced',
            'CommunicationRecorded','MilestoneRecorded',
            'VersionCreated','ReleaseRecorded',
            'ExportRequested','ExportGenerated',
            'AI_ObservationAdded','AI_NoteDictionaryAdded','AI_DecisionDictionaryAdded','AI_ExplanationProvided'
        )
    )
) STRICT;

CREATE INDEX IF NOT EXISTS idx_event_case_time ON case_event_log (tenant_id, case_id, recorded_at);
CREATE INDEX IF NOT EXISTS idx_event_case_type ON case_event_log (tenant_id, case_id, event_type);

-- Append-only triggers for case_event_log
CREATE TRIGGER IF NOT EXISTS trg_case_event_log_no_update
BEFORE UPDATE ON case_event_log
BEGIN
    SELECT RAISE(ABORT, 'case_event_log is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_case_event_log_no_delete
BEFORE DELETE ON case_event_log
BEGIN
    SELECT RAISE(ABORT, 'case_event_log is append-only');
END;

-- Objects (append-only)
CREATE TABLE IF NOT EXISTS objects (
    object_id        TEXT PRIMARY KEY,
    tenant_id        TEXT NOT NULL,
    case_id          TEXT NOT NULL,
    kind             TEXT NOT NULL,
    canonical_name   TEXT NOT NULL,
    content_hash     BLOB NOT NULL,
    mime_type        TEXT NOT NULL,
    byte_size        INTEGER NOT NULL,
    folder_path      TEXT,
    occurred_at      TEXT,
    storage_path     TEXT NOT NULL,
    source_event_id  TEXT NOT NULL,
    recorded_at      TEXT NOT NULL,
    FOREIGN KEY (case_id) REFERENCES cases(case_id) ON DELETE RESTRICT,
    FOREIGN KEY (source_event_id) REFERENCES case_event_log(event_id) ON DELETE RESTRICT,
    CHECK (byte_size >= 0),
    CHECK (length(content_hash) = 32)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_objects_case_name ON objects (tenant_id, case_id, canonical_name);
CREATE INDEX IF NOT EXISTS idx_objects_case_hash ON objects (tenant_id, case_id, content_hash);

-- Append-only triggers for objects
CREATE TRIGGER IF NOT EXISTS trg_objects_no_update
BEFORE UPDATE ON objects
BEGIN
    SELECT RAISE(ABORT, 'objects is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_objects_no_delete
BEFORE DELETE ON objects
BEGIN
    SELECT RAISE(ABORT, 'objects is append-only');
END;

-- Case snapshot (derived, updateable)
CREATE TABLE IF NOT EXISTS case_snapshot (
    case_id            TEXT PRIMARY KEY,
    tenant_id          TEXT NOT NULL,
    snapshot_version   INTEGER NOT NULL,
    materialized_json  TEXT NOT NULL,
    snapshot_hash      BLOB NOT NULL,
    chain_head_hash    BLOB NOT NULL,
    materialized_at    TEXT NOT NULL,
    FOREIGN KEY (case_id) REFERENCES cases(case_id) ON DELETE RESTRICT,
    CHECK (snapshot_version >= 1),
    CHECK (json_valid(materialized_json)),
    CHECK (length(snapshot_hash) = 32),
    CHECK (length(chain_head_hash) = 32)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_snapshot_tenant ON case_snapshot (tenant_id);

-- Case versions (append-only)
CREATE TABLE IF NOT EXISTS case_versions (
    version_id        TEXT PRIMARY KEY,
    tenant_id         TEXT NOT NULL,
    case_id           TEXT NOT NULL,
    parent_version_id TEXT,
    source_event_id   TEXT NOT NULL,
    snapshot_hash     BLOB NOT NULL,
    chain_head_hash   BLOB NOT NULL,
    purpose           TEXT NOT NULL,
    message           TEXT NOT NULL,
    recorded_at       TEXT NOT NULL,
    author_actor_id   TEXT NOT NULL,
    author_device_id  TEXT NOT NULL,
    signing_key_id    TEXT,
    signature         BLOB,
    FOREIGN KEY (case_id) REFERENCES cases(case_id) ON DELETE RESTRICT,
    FOREIGN KEY (parent_version_id) REFERENCES case_versions(version_id) ON DELETE RESTRICT,
    FOREIGN KEY (source_event_id) REFERENCES case_event_log(event_id) ON DELETE RESTRICT,
    FOREIGN KEY (author_actor_id) REFERENCES actors(actor_id) ON DELETE RESTRICT,
    FOREIGN KEY (author_device_id) REFERENCES devices(device_id) ON DELETE RESTRICT,
    FOREIGN KEY (signing_key_id) REFERENCES signing_keys(signing_key_id) ON DELETE RESTRICT,
    CHECK (length(snapshot_hash) = 32),
    CHECK (length(chain_head_hash) = 32),
    CHECK (signature IS NULL OR length(signature) = 64)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_versions_case_time ON case_versions (tenant_id, case_id, recorded_at);

-- Append-only triggers for case_versions
CREATE TRIGGER IF NOT EXISTS trg_case_versions_no_update
BEFORE UPDATE ON case_versions
BEGIN
    SELECT RAISE(ABORT, 'case_versions is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_case_versions_no_delete
BEFORE DELETE ON case_versions
BEGIN
    SELECT RAISE(ABORT, 'case_versions is append-only');
END;

-- Exports (append-only)
CREATE TABLE IF NOT EXISTS exports (
    export_id        TEXT PRIMARY KEY,
    tenant_id        TEXT NOT NULL,
    case_id          TEXT NOT NULL,
    version_id       TEXT NOT NULL,
    export_profile   TEXT NOT NULL,
    seal_hash        BLOB NOT NULL,
    export_path      TEXT NOT NULL,
    source_event_id  TEXT NOT NULL,
    recorded_at      TEXT NOT NULL,
    actor_id         TEXT NOT NULL,
    device_id        TEXT NOT NULL,
    FOREIGN KEY (case_id) REFERENCES cases(case_id) ON DELETE RESTRICT,
    FOREIGN KEY (version_id) REFERENCES case_versions(version_id) ON DELETE RESTRICT,
    FOREIGN KEY (source_event_id) REFERENCES case_event_log(event_id) ON DELETE RESTRICT,
    FOREIGN KEY (actor_id) REFERENCES actors(actor_id) ON DELETE RESTRICT,
    FOREIGN KEY (device_id) REFERENCES devices(device_id) ON DELETE RESTRICT,
    CHECK (length(seal_hash) = 32)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_exports_case_time ON exports (tenant_id, case_id, recorded_at);
CREATE INDEX IF NOT EXISTS idx_exports_case_version ON exports (tenant_id, case_id, version_id);

-- Append-only triggers for exports
CREATE TRIGGER IF NOT EXISTS trg_exports_no_update
BEFORE UPDATE ON exports
BEGIN
    SELECT RAISE(ABORT, 'exports is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_exports_no_delete
BEFORE DELETE ON exports
BEGIN
    SELECT RAISE(ABORT, 'exports is append-only');
END;

-- Releases (append-only)
CREATE TABLE IF NOT EXISTS releases (
    release_id      TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL,
    case_id         TEXT NOT NULL,
    version_id      TEXT NOT NULL,
    export_id       TEXT,
    export_seal     BLOB NOT NULL,
    recipient       TEXT NOT NULL,
    method          TEXT NOT NULL,
    reference       TEXT,
    source_event_id TEXT NOT NULL,
    recorded_at     TEXT NOT NULL,
    actor_id        TEXT NOT NULL,
    device_id       TEXT NOT NULL,
    FOREIGN KEY (case_id) REFERENCES cases(case_id) ON DELETE RESTRICT,
    FOREIGN KEY (version_id) REFERENCES case_versions(version_id) ON DELETE RESTRICT,
    FOREIGN KEY (export_id) REFERENCES exports(export_id) ON DELETE RESTRICT,
    FOREIGN KEY (source_event_id) REFERENCES case_event_log(event_id) ON DELETE RESTRICT,
    FOREIGN KEY (actor_id) REFERENCES actors(actor_id) ON DELETE RESTRICT,
    FOREIGN KEY (device_id) REFERENCES devices(device_id) ON DELETE RESTRICT,
    CHECK (length(export_seal) = 32)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_releases_case_time ON releases (tenant_id, case_id, recorded_at);

-- Append-only triggers for releases
CREATE TRIGGER IF NOT EXISTS trg_releases_no_update
BEFORE UPDATE ON releases
BEGIN
    SELECT RAISE(ABORT, 'releases is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_releases_no_delete
BEFORE DELETE ON releases
BEGIN
    SELECT RAISE(ABORT, 'releases is append-only');
END;

-- Verification runs (append-only)
CREATE TABLE IF NOT EXISTS verification_runs (
    verification_id TEXT PRIMARY KEY,
    tenant_id       TEXT NOT NULL,
    target_type     TEXT NOT NULL,
    case_id         TEXT,
    export_id       TEXT,
    status          TEXT NOT NULL,
    first_error     TEXT,
    report_json     TEXT NOT NULL,
    recorded_at     TEXT NOT NULL,
    actor_id        TEXT NOT NULL,
    device_id       TEXT NOT NULL,
    FOREIGN KEY (case_id) REFERENCES cases(case_id) ON DELETE RESTRICT,
    FOREIGN KEY (export_id) REFERENCES exports(export_id) ON DELETE RESTRICT,
    FOREIGN KEY (actor_id) REFERENCES actors(actor_id) ON DELETE RESTRICT,
    FOREIGN KEY (device_id) REFERENCES devices(device_id) ON DELETE RESTRICT,
    CHECK (target_type IN ('case','export')),
    CHECK (status IN ('ok','broken')),
    CHECK (json_valid(report_json)),
    CHECK (
        (target_type = 'case' AND case_id IS NOT NULL AND export_id IS NULL) OR
        (target_type = 'export' AND export_id IS NOT NULL)
    )
) STRICT;

CREATE INDEX IF NOT EXISTS idx_verification_case_time ON verification_runs (tenant_id, case_id, recorded_at);
CREATE INDEX IF NOT EXISTS idx_verification_export_time ON verification_runs (tenant_id, export_id, recorded_at);

-- Append-only triggers for verification_runs
CREATE TRIGGER IF NOT EXISTS trg_verification_runs_no_update
BEFORE UPDATE ON verification_runs
BEGIN
    SELECT RAISE(ABORT, 'verification_runs is append-only');
END;

CREATE TRIGGER IF NOT EXISTS trg_verification_runs_no_delete
BEFORE DELETE ON verification_runs
BEGIN
    SELECT RAISE(ABORT, 'verification_runs is append-only');
END;

-- Case ACL (current-state RBAC)
CREATE TABLE IF NOT EXISTS case_acl (
    tenant_id   TEXT NOT NULL,
    case_id     TEXT NOT NULL,
    actor_id    TEXT NOT NULL,
    role        TEXT NOT NULL,
    granted_at  TEXT NOT NULL,
    PRIMARY KEY (tenant_id, case_id, actor_id),
    FOREIGN KEY (case_id) REFERENCES cases(case_id) ON DELETE RESTRICT,
    FOREIGN KEY (actor_id) REFERENCES actors(actor_id) ON DELETE RESTRICT,
    CHECK (role IN ('owner','editor','viewer','ai'))
) STRICT;

CREATE INDEX IF NOT EXISTS idx_acl_case ON case_acl (tenant_id, case_id);
"#;

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn test_schema_creation() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        initialize(&conn).unwrap();

        // Verify tables exist
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();

        assert!(tables.contains(&"cases".to_string()));
        assert!(tables.contains(&"case_event_log".to_string()));
        assert!(tables.contains(&"objects".to_string()));
        assert!(tables.contains(&"actors".to_string()));
        assert!(tables.contains(&"devices".to_string()));
    }

    #[test]
    fn test_append_only_trigger() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        initialize(&conn).unwrap();

        // Insert test actor and device first
        conn.execute(
            "INSERT INTO actors (actor_id, tenant_id, kind, display_name, created_at) VALUES ('act_test', 'ten_test', 'human', 'Test', '2024-01-01T00:00:00Z')",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO devices (device_id, tenant_id, label, created_at) VALUES ('dev_test', 'ten_test', 'Test Device', '2024-01-01T00:00:00Z')",
            [],
        ).unwrap();

        // Insert a case
        conn.execute(
            "INSERT INTO cases (case_id, tenant_id, title, category, status, created_at, created_by, created_device_id) VALUES ('cas_test', 'ten_test', 'Test', 'incident', 'open', '2024-01-01T00:00:00Z', 'act_test', 'dev_test')",
            [],
        ).unwrap();

        // Insert an event
        let event_hash = [0u8; 32];
        let chain_head = [0u8; 32];
        conn.execute(
            "INSERT INTO case_event_log (event_id, tenant_id, case_id, actor_id, device_id, event_type, payload_json, payload_schema_version, recorded_at, event_hash, chain_head_hash) VALUES ('evt_test', 'ten_test', 'cas_test', 'act_test', 'dev_test', 'CaseCreated', '{\"type\":\"CaseCreated\",\"title\":\"Test\",\"category\":\"incident\",\"status\":\"open\"}', 1, '2024-01-01T00:00:00Z', ?, ?)",
            [&event_hash[..], &chain_head[..]],
        ).unwrap();

        // Try to update (should fail)
        let result = conn.execute(
            "UPDATE case_event_log SET payload_json = '{}' WHERE event_id = 'evt_test'",
            [],
        );
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("append-only"));

        // Try to delete (should fail)
        let result = conn.execute(
            "DELETE FROM case_event_log WHERE event_id = 'evt_test'",
            [],
        );
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("append-only"));
    }
}
