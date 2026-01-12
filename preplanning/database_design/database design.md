# Universal CaseBook — Database Design (SQLite)

## Goals
- **Offline-authoritative** storage in a single SQLite file.
- **Append-only truth** enforced with triggers.
- **Deterministic verification** supported by storing canonical JSON and cryptographic hashes.
- **Fast UI reads** via snapshots and indexes.
- **Migration-driven** evolution (no ad-hoc schema changes).

## SQLite configuration (required)
These are set on every connection opened by the kernel.

```sql
PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;
PRAGMA synchronous = FULL;
PRAGMA busy_timeout = 5000;
PRAGMA temp_store = MEMORY;
```

Notes:
- WAL mode enables concurrent reads with a single writer.
- `synchronous = FULL` prioritizes durability for evidentiary logs.

## Type conventions
- **IDs**: ULID strings (`TEXT`).
- **Timestamps**: RFC 3339/ISO-8601 UTC strings (`TEXT`).
- **Hashes**: BLAKE3 32-byte digests (`BLOB`).
- **Signatures**: Ed25519 64-byte signatures (`BLOB`).
- **JSON**: canonical UTF-8 JSON stored as `TEXT`.

Kernel responsibilities:
- Canonicalize JSON before insert.
- Compute all hashes and signatures.

Database responsibilities:
- Enforce append-only for truth tables.
- Enforce foreign keys and basic structural validity.
- Enforce allowed `event_type` values.

## Time model (recorded vs occurred)
- `recorded_at` is the authoritative commit time for append-only truth tables (used for ordering and hashing).
- `occurred_at` (when needed) is carried inside `payload_json` as a domain timestamp (e.g., log time, acquisition time).
- The database stores `occurred_at` only as part of the canonical payload JSON; it is not a first-class column.

## Event types (fixed allowlist)
The database enforces that no domain-specific event types appear.

Allowlist:

- `CaseCreated`
- `CaseRenamed`
- `StatusChanged`
- `NoteAdded`
- `NoteCorrected`
- `ObjectAdded`
- `ObjectReplaced`
- `CommunicationRecorded`
- `MilestoneRecorded`
- `VersionCreated`
- `ReleaseRecorded`
- `ExportRequested`
- `ExportGenerated`
- `AI_ObservationAdded`
- `AI_NoteDictionaryAdded`
- `AI_DecisionDictionaryAdded`
- `AI_ExplanationProvided`

## Core schema (DDL)
The schema below is intentionally conservative and boring.

### cases
```sql
CREATE TABLE IF NOT EXISTS cases (
  case_id     TEXT PRIMARY KEY,
  tenant_id   TEXT NOT NULL,
  title       TEXT NOT NULL,
  category    TEXT NOT NULL,
  status      TEXT NOT NULL,
  created_at  TEXT NOT NULL,
  created_by  TEXT NOT NULL,
  created_device_id TEXT NOT NULL,

  FOREIGN KEY (created_by) REFERENCES actors(actor_id) ON DELETE RESTRICT,
  FOREIGN KEY (created_device_id) REFERENCES devices(device_id) ON DELETE RESTRICT
) STRICT;

CREATE INDEX IF NOT EXISTS idx_cases_tenant_created
  ON cases (tenant_id, created_at);
```

Notes:
- `cases` is a **registry/current index** for listing.
- Case changes must be driven by events; the kernel may update this table as a derived convenience.

### case_event_log (append-only)
```sql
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

CREATE INDEX IF NOT EXISTS idx_event_case_time
  ON case_event_log (tenant_id, case_id, recorded_at);

CREATE INDEX IF NOT EXISTS idx_event_case_type
  ON case_event_log (tenant_id, case_id, event_type);
```

Append-only enforcement:

```sql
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
```

### objects (append-only)
```sql
CREATE TABLE IF NOT EXISTS objects (
  object_id        TEXT PRIMARY KEY,
  tenant_id        TEXT NOT NULL,
  case_id          TEXT NOT NULL,
  kind             TEXT NOT NULL,
  canonical_name   TEXT NOT NULL,
  content_hash     BLOB NOT NULL,
  mime_type        TEXT NOT NULL,
  byte_size        INTEGER NOT NULL,
  storage_path     TEXT NOT NULL,
  source_event_id  TEXT NOT NULL,
  recorded_at      TEXT NOT NULL,

  FOREIGN KEY (case_id) REFERENCES cases(case_id) ON DELETE RESTRICT,
  FOREIGN KEY (source_event_id) REFERENCES case_event_log(event_id) ON DELETE RESTRICT,

  CHECK (byte_size >= 0),
  CHECK (length(content_hash) = 32)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_objects_case_name
  ON objects (tenant_id, case_id, canonical_name);

CREATE INDEX IF NOT EXISTS idx_objects_case_hash
  ON objects (tenant_id, case_id, content_hash);
```

Append-only enforcement:

```sql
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
```

### case_snapshot (derived, updateable)
```sql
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

CREATE INDEX IF NOT EXISTS idx_snapshot_tenant
  ON case_snapshot (tenant_id);
```

Notes:
- Snapshots are materialized state. Updates are allowed.
- The snapshot hash is still proof-verifiable.

### case_versions (append-only)
```sql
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

CREATE INDEX IF NOT EXISTS idx_versions_case_time
  ON case_versions (tenant_id, case_id, recorded_at);
```

Append-only enforcement:

```sql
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
```

### exports (append-only)
```sql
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

CREATE INDEX IF NOT EXISTS idx_exports_case_time
  ON exports (tenant_id, case_id, recorded_at);

CREATE INDEX IF NOT EXISTS idx_exports_case_version
  ON exports (tenant_id, case_id, version_id);
```

Append-only enforcement:

```sql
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
```

### releases (append-only)
```sql
CREATE TABLE IF NOT EXISTS releases (
  release_id   TEXT PRIMARY KEY,
  tenant_id    TEXT NOT NULL,
  case_id      TEXT NOT NULL,
  version_id   TEXT NOT NULL,
  export_id    TEXT,
  export_seal  BLOB NOT NULL,
  recipient    TEXT NOT NULL,
  method       TEXT NOT NULL,
  reference    TEXT,
  source_event_id TEXT NOT NULL,
  recorded_at  TEXT NOT NULL,
  actor_id     TEXT NOT NULL,
  device_id    TEXT NOT NULL,

  FOREIGN KEY (case_id) REFERENCES cases(case_id) ON DELETE RESTRICT,
  FOREIGN KEY (version_id) REFERENCES case_versions(version_id) ON DELETE RESTRICT,
  FOREIGN KEY (export_id) REFERENCES exports(export_id) ON DELETE RESTRICT,
  FOREIGN KEY (source_event_id) REFERENCES case_event_log(event_id) ON DELETE RESTRICT,
  FOREIGN KEY (actor_id) REFERENCES actors(actor_id) ON DELETE RESTRICT,
  FOREIGN KEY (device_id) REFERENCES devices(device_id) ON DELETE RESTRICT,

  CHECK (length(export_seal) = 32)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_releases_case_time
  ON releases (tenant_id, case_id, recorded_at);
```

Append-only enforcement:

```sql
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
```

### verification_runs (append-only)
```sql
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

CREATE INDEX IF NOT EXISTS idx_verification_case_time
  ON verification_runs (tenant_id, case_id, recorded_at);

CREATE INDEX IF NOT EXISTS idx_verification_export_time
  ON verification_runs (tenant_id, export_id, recorded_at);
```

Append-only enforcement:

```sql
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
```

## Security support tables (operational, not part of the proof chain)
These tables support identity, RBAC, and key management. While `actor_id`/`device_id` are referenced by truth tables for traceability, these tables are not hashed into the event chain by default.

### actors
```sql
CREATE TABLE IF NOT EXISTS actors (
  actor_id      TEXT PRIMARY KEY,
  tenant_id     TEXT NOT NULL,
  kind          TEXT NOT NULL,
  display_name  TEXT NOT NULL,
  created_at    TEXT NOT NULL,

  CHECK (kind IN ('human','system','ai'))
) STRICT;

CREATE INDEX IF NOT EXISTS idx_actors_tenant
  ON actors (tenant_id);
```

### devices
```sql
CREATE TABLE IF NOT EXISTS devices (
  device_id     TEXT PRIMARY KEY,
  tenant_id     TEXT NOT NULL,
  label         TEXT NOT NULL,
  created_at    TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS idx_devices_tenant
  ON devices (tenant_id);
```

### case_acl (current-state RBAC)
```sql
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

CREATE INDEX IF NOT EXISTS idx_acl_case
  ON case_acl (tenant_id, case_id);
```

### signing_keys (public keys for signature verification)
```sql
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
```

## Transaction boundary (kernel rule)
Every command that mutates truth is executed in a **single SQLite transaction**:

- insert event row
- insert object rows (if any)
- insert version/export/release rows (if any)
- insert verification run rows (if any)
- update snapshot (if configured)
- update case registry fields (derived)

If any step fails, nothing is committed.
