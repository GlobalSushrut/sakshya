# Universal CaseBook — Architecture

## Architecture intent
This architecture is designed to be:

- **Offline-authoritative**: the local machine is the source of truth.
- **Append-only**: history is not rewritten; corrections are new facts.
- **Deterministic**: canonical JSON + stable hashing + reproducible exports.
- **Small surface area**: few concepts, fixed event types, minimal moving parts.

## v1 product wedge (DFIR / investigations)
SĀKSHYA is designed to win a specific, budgeted problem first: building a **defensible evidence pack** during incident response / investigations, without requiring internet access.

### What SĀKSHYA is (v1)
- A **tamper-evident case notebook** (events + immutable objects) with a provable timeline.
- A deterministic **evidence pack generator** for handoff to counsel/insurer/auditor/third party.
- A local-first tool that can sit beside existing DFIR stacks (SIEM/EDR/SOAR) without replacing them.

### What SĀKSHYA is not (v1)
- Not a SIEM, EDR, SOAR, ticketing system, or eDiscovery review platform.
- Not a remote “cloud of truth”; cloud sync is explicitly non-authoritative.

### Design implications
- **Ingestion must be frictionless** (folder/zip drag-drop, CLI ingest) while preserving original metadata in the event log.
- **Verification must be first-class** (local verification + verification of exported packs).
- **Exports must be profile-driven** (e.g., internal, counsel, insurer) without rewriting history.

### Time model (recorded vs occurred)
- `recorded_at`: when the kernel commits the event locally (authoritative ordering for the hash chain).
- `occurred_at`: optional domain timestamp stored in payload (e.g., log time, acquisition time, interview time).
- UI must never hide `recorded_at`; when `occurred_at` exists, show both.

## High-level architecture

```text
┌─────────────────────────────────────────────┐
│                 Next.js UI                  │
│  - tables + forms                           │
│  - keyboard-first capture panel             │
│  - calls kernel for all mutations           │
└───────────────────────┬─────────────────────┘
                        │ Commands / Queries
                        │ (local loopback)
┌───────────────────────▼─────────────────────┐
│                 Rust Kernel                 │
│  - ACL + validation                          │
│  - canonical JSON                            │
│  - event hashing + chain heads               │
│  - signatures (optional)                     │
│  - snapshot materialization                  │
│  - export + verify orchestration             │
└───────────────┬───────────────────────┬─────┘
                │                       │
                │ SQL (transactional)   │ CAS I/O
┌───────────────▼───────────────┐   ┌──▼──────────────────────────┐
│          SQLite (WAL)         │   │     Local Object Store       │
│  - cases                      │   │  objects/blobs/<hash>        │
│  - append-only event log      │   │  (immutable content)         │
│  - append-only versions       │   └──────────────────────────────┘
│  - append-only releases       │
│  - updateable case snapshots  │
└───────────────────────────────┘
```

## Deployment topology (v1)
### Local-first, single-node
The system runs entirely on one machine.

- **UI**: Next.js runs locally (dev server in development; packaged/static in production).
- **Kernel**: Rust service process bound to loopback only (`127.0.0.1`).
- **DB**: one SQLite file on local disk.
- **Objects**: one local directory for the CAS store.

This topology is sufficient to meet “enterprise-grade done”:

- create case offline
- append events/objects
- finalize version
- record release
- export pack
- verify pack offline

Cloud replication is a later concern and is intentionally not part of authority.

### Replication stance (future)
Replication (if added later) is a convenience transport layer, not an authority layer:

- The authoritative truth remains the local append-only log on each device.
- Any remote service is assumed untrusted; verification remains local/offline-capable.
- “Merge” is never a rewrite; imported material is recorded as new events that reference what was imported.

### Integration surfaces (v1)
SĀKSHYA’s “integration” story is intentionally narrow in v1:

- **Ingest**: UI drag/drop and a local CLI can feed files/folders/zips to the kernel.
- **Export**: deterministic ZIP packs + verification reports are the primary output artifact.
- **Connectors (optional)**: external tools may write collector output to disk; SĀKSHYA ingests from disk. No direct network integrations are required for v1.

### Storage locations (deterministic)
A single “data root” directory anchors everything:

```text
<DATA_ROOT>/
  casebook.db
  objects/
    blobs/
  exports/
    <case_id>/
      <version_id>/
```

The kernel is configured with `DATA_ROOT` and never guesses paths.

## Component responsibilities
### UI responsibilities
- Present cases list, case detail, versions/exports.
- Collect capture inputs (note, file, message, milestone, AI).
- Never compute authoritative hashes.
- Never write to SQLite directly.

UI obtains all authoritative values (IDs, hashes, chain heads) from the kernel.

### CLI / connector responsibilities
- Provide bulk ingestion from disk (folders/zips) and optional one-shot integrations.
- Never compute authoritative hashes.
- Never write to SQLite directly.

### Kernel responsibilities
The kernel is the truth authority.

- Enforce foundational laws:
  - case binding
  - append-only truth
  - canonical form
  - deterministic export
  - proof-ready
  - offline authority
- Validate payloads by `event_type`.
- Canonicalize JSON before persistence.
- Compute:
  - `event_hash`
  - `chain_head_hash`
  - `snapshot_hash`
  - `object content_hash`
- Produce/verify signatures (optional).
- Orchestrate export + verification.

### SQLite responsibilities
SQLite stores:

- authoritative append-only log of events
- append-only versions and releases
- derived snapshot for performance

SQLite enforces:

- foreign keys
- allowed `event_type` values (allowlist)
- append-only constraints via `BEFORE UPDATE/DELETE` triggers

### Object store responsibilities
The CAS store is:

- immutable content addressed by BLAKE3 hash
- safe for deduplication
- stable for export reproduction

The CAS does not contain business metadata; metadata lives in SQLite.

## Read model vs write model
### Write model
- All mutations are **commands**.
- Commands append to the log (`case_event_log`) and optionally add objects.
- The kernel performs each command in a **single SQLite transaction**.

### Read model
- The UI reads primarily from:
  - `cases` (listing)
  - `case_snapshot` (current state)
  - `case_event_log` (timeline)
  - `case_versions` (checkpoints)
  - `exports` (derived pack registry)
  - `releases` (handoffs)
  - `verification_runs` (local verification history)

Snapshots exist to keep UI reads cheap and stable.

## Evidence lifecycle (DFIR-friendly)
SĀKSHYA’s value shows up in the end-to-end evidence lifecycle:

1. **Intake**: create case; record external references (incident ID, customer ticket, regulator ref) as events.
2. **Collect / ingest**: add objects from disk (single file or bulk folder/zip). Preserve acquisition metadata in the event payloads.
3. **Annotate**: add notes/communications/milestones that reference objects/events.
4. **Verify**: run verification on-demand (and/or periodically) to detect tampering or missing blobs early.
5. **Checkpoint**: create a `Version` for review/report draft milestones.
6. **Export**: generate a deterministic evidence pack ZIP from a version and an export profile.
7. **Release / handoff**: record external handoffs (to counsel/insurer/client) as append-only releases.
8. **Third-party verify**: allow a recipient to verify the export pack offline.

## Authoritative command flows
### 1) Create case
1. UI sends `CreateCase` command.
2. Kernel validates actor role.
3. Kernel appends `CaseCreated` event.
4. Kernel creates row in `cases` registry.
5. Kernel materializes snapshot.

Outputs:
- `case_id`
- initial `chain_head_hash`

### 2) Add a note
1. UI sends `NoteAdded` with structured payload.
2. Kernel canonicalizes payload JSON.
3. Kernel loads last `chain_head_hash` for the case.
4. Kernel computes hashes and appends new event.
5. Kernel updates snapshot reducer state.

### 3) Add an object (file)
1. UI sends file bytes + metadata.
2. Kernel computes `content_hash = BLAKE3(file_bytes)`.
3. Kernel writes blob to CAS path derived from hash (idempotent).
4. Kernel appends `ObjectAdded` event.
5. Kernel appends row to `objects` table referencing the source event.
6. Kernel materializes snapshot.

### 4) Correct a note
1. UI sends `NoteCorrected` referencing the original `note_id` or source event.
2. Kernel appends the correction as a new event.
3. Snapshot reducer deterministically applies the correction rule.

The original note remains present in the timeline.

### 5) Finalize a version
1. UI sends `VersionCreated` command (purpose + message).
2. Kernel ensures snapshot is current.
3. Kernel inserts `case_versions` row with:
   - `snapshot_hash`
   - `chain_head_hash`
4. Optional signature recorded.

### 6) Record a release
1. UI sends `ReleaseRecorded` command.
2. Kernel validates version exists for the case.
3. Kernel inserts `releases` row.
4. Kernel appends `ReleaseRecorded` event for timeline completeness.

## Deterministic export pipeline
Exports are derived products; they do not change truth.

Inputs:
- `case_id`, `version_id`
- version row (snapshot hash + chain head hash)
- all events up to the version chain head
- objects referenced by those events (or policy-defined scope)

Steps:
1. Load case metadata + version metadata.
2. Gather events and render:
   - `timeline.csv` (stable ordering)
   - `notes.md` and `decisions.md` (stable sections)
3. Gather objects:
   - copy blobs into `04_OBJECTS/` with deterministic filenames
4. Write `manifest.json` as canonical JSON.
5. Write `seal.txt` as a stable digest over the manifest (policy-defined).
6. Produce ZIP deterministically:
   - fixed entry order
   - fixed timestamps
   - fixed permissions
   - fixed compression settings

Output:
- a byte-identical ZIP for the same case+version.

### Exports vs releases (handoff semantics)
- An **export** is a deterministic, derived artifact produced from `(case_id, version_id, export_profile)`.
- A **release** is an append-only record of a real-world handoff (who/what/when/why), typically referencing:
  - `case_id`
  - `version_id`
  - the export’s `seal` (or equivalent identifier)
  - recipient identity (organization/person) and delivery method

Releasing the same version multiple times (to different recipients or via different methods) creates multiple release records; releases never mutate exports and exports never mutate the case.

## Offline verification pipeline
Verification operates without any server:

- recompute event hashes
- recompute chain head
- validate snapshot hash
- validate object hashes
- validate signatures (if keys are available)

Verification returns:

```json
{
  "status": "ok|broken",
  "first_error": "...",
  "missing_objects": [],
  "signature_status": {}
}
```

## Multi-tenant model
`tenant_id` is present on all authoritative tables.

Kernel rules:
- every command is executed under a `tenant_id`
- all queries are tenant-scoped
- cross-tenant reads are prohibited

## Trust boundaries and threat model (v1)
SĀKSHYA is **tamper-evident**, not “tamper-proof”. The architecture aims to make accidental corruption and malicious modification detectable.

Trust boundaries:

- **Kernel** is the trusted computing base (TCB). It is the only component allowed to create authoritative hashes, chain heads, signatures, versions, and exports.
- **UI** is untrusted for correctness. It may be buggy or compromised; therefore it never writes to SQLite directly.
- **SQLite + object store** are treated as untrusted storage at rest: they may be corrupted or modified. Verification must detect inconsistencies.
- **OS / filesystem / hardware** are out of scope for cryptographic guarantees. If an attacker can replace the kernel binary, they can subvert the system.

Operational expectations:

- Use OS-level protections for confidentiality and availability (full-disk encryption, file permissions, backups).
- Use verification routinely to detect early corruption/tampering (especially before exports/releases).

## Security boundaries
### RBAC enforcement
RBAC is enforced in the kernel, not the UI.

- `owner`: full control
- `editor`: append events/objects, create versions
- `viewer`: read-only
- `ai`: restricted to `AI_*` event types

### AI limitations
AI actors:
- may only emit `AI_*` events
- cannot create releases
- cannot change status unless explicitly allowed by policy

### Key management
- Public keys are stored for verification.
- Private keys never leave the device.
- Signatures are optional but supported from day one.

## Concurrency and integrity
- SQLite is single-writer; WAL supports concurrent readers.
- Kernel serializes write commands per database.
- Every write command is a single transaction.
- Append-only triggers prevent accidental mutation.

## Observability (local)
The kernel should log:
- command name
- case_id
- event_id
- resulting chain_head_hash
- duration

Logs must not leak object contents or sensitive payload fields.

## Evolution strategy
The system evolves without breaking proofs:

- Event payloads use `payload_schema_version`.
- User-defined event types are not allowed.
- New event types may be introduced only via kernel+DB migrations (enumerated allowlist remains authoritative).
- New payload versions are handled by the kernel.
- Database schema changes are migration-driven.

Derived artifacts (snapshots, exports) can change format only if versioned and still verifiable.
