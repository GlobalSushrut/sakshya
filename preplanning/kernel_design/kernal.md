# Universal CaseBook — Kernel Design (Rust)

## Kernel role
The kernel is the only component allowed to mutate truth.

It owns:
- validation
- canonicalization
- hash chaining
- signature production/verification
- append-only enforcement semantics
- snapshot materialization
- deterministic export + verification

The UI never writes to SQLite directly.

## v1 kernel priorities (DFIR / investigations)
- Make the system produce a defensible, verifier-friendly evidence pack with minimal ceremony.
- Preserve provenance for intake (where did this file/log/note come from, when was it recorded, who recorded it, on what device).
- Make verification first-class (local DB/CAS verification and export-pack verification).
- Treat exports as deterministic derived products; treat releases as append-only records of real-world handoffs.
- Support bulk intake and pack import as tooling (UI + CLI), without expanding the trusted computing base.

## Time semantics (recorded vs occurred)
- `recorded_at` is assigned by the kernel when an event is committed and is the authoritative ordering input to the hash chain.
- `occurred_at` is optional domain time carried inside the payload (e.g., log timestamp, acquisition time).
- The kernel must tolerate imperfect device clocks; ordering is preserved by the append sequence + chain head, not by wall-clock accuracy.

## Public surface (commands + queries)
The kernel exposes two kinds of operations:

- **Commands** (mutate truth)
  - always append events
  - always return new chain head
- **Queries** (read-only)
  - read from snapshots + indexes
  - optionally replay events for verification

This makes the system predictable:

- if you want to change something: append an event
- if you want to know something: query derived state + evidence

### Command set (v1)
- `CreateCase` (emits `CaseCreated`)
- `RenameCase` (emits `CaseRenamed`)
- `ChangeStatus` (emits `StatusChanged`)
- `AddNote` (emits `NoteAdded`)
- `CorrectNote` (emits `NoteCorrected`)
- `AddObject` (emits `ObjectAdded`)
- `ReplaceObject` (emits `ObjectReplaced`)
- `RecordCommunication` (emits `CommunicationRecorded`)
- `RecordMilestone` (emits `MilestoneRecorded`)
- `CreateVersion` (emits `VersionCreated`)
- `RequestExport` (emits `ExportRequested`, then `ExportGenerated`)
- `RecordRelease` (emits `ReleaseRecorded`)
- `ImportExportPack` (emits `MilestoneRecorded` + `ObjectAdded` events as needed)

### Query set (v1)
- `ListCases`, `GetCase`
- `QueryTimeline`, `GetEvent`
- `GetSnapshot`
- `ListVersions`, `GetVersion`
- `ListExports`, `GetExport`
- `VerifyCase`
- `VerifyExportPack`

## Deterministic primitives
### IDs
- Use **ULID** for all primary identifiers.
- Generate with a monotonic ULID factory to preserve ordering under same-millisecond bursts.

### Canonical JSON
Canonicalize event payloads using an RFC 8785-compatible canonicalizer.

Kernel invariant:
- the stored `payload_json` bytes are canonical
- therefore the same semantic payload yields the same `payload_json` bytes (eliminating proof failures caused only by formatting differences)

### Hashes
- Hash function: **BLAKE3**
- Digest size: 32 bytes

Constants:

- `HASH_LEN = 32`
- `SIG_LEN = 64`
- `GENESIS_CHAIN_HEAD = [0u8; 32]`

### Domain separation
All hashes and signatures must be domain-separated by prefixing the hashed/signed message with a fixed ASCII string.

Recommended prefixes:

- `sakshya:event_hash:v1`
- `sakshya:chain_head:v1`
- `sakshya:snapshot_hash:v1`
- `sakshya:export_seal:v1`
- `sakshya:object_hash:v1`
- `sakshya:event_sig:v1`
- `sakshya:version_sig:v1`

## Identity, devices, and keys
### Actors
- `actor_id` identifies the responsible human or system actor.
- Actor role resolution is kernel-owned and used for ACL and policy checks.

### Devices
- Each installation has a stable `device_id`.
- Every appended event records `device_id` for traceability.

### Keys
- Signature algorithm: **Ed25519**.
- Private keys never leave the device; signing is performed via an OS key store or a hardware-backed provider.
- Public keys and key metadata are persisted for offline verification.
- Key rotation must be supported without invalidating historical proofs (old public keys remain available for verification).

## Policy model (v1)
Policy gates what events can be emitted, by whom, and with what required payload structure.

Minimum enforced rules:

- **Event-type allowlist** is authoritative (DB + kernel).
- **AI actor constraints**: AI actors may only emit `AI_*` event types.
- **Evidence-link requirements** (workflow policy): policy may require that certain event types include links to objects/events (e.g., AI claims must cite evidence).
- **Export profiles** constrain what is included in derived exports without rewriting truth.

### RBAC (minimum)
The kernel enforces RBAC; the UI is not trusted.

- `owner`: all commands
- `editor`: all commands except `RecordRelease` (release is a handoff decision)
- `viewer`: queries only
- `ai`: queries + `AI_*` events only

## Event append pipeline (authoritative)
The append pipeline is the core of the system.

Input:
- `tenant_id`, `case_id`, `actor_id`, `device_id`
- `event_type` (fixed allowlist)
- `payload` (structured object; may include `occurred_at`)
- optional `signing_key_id` + private key handle

Steps (single transaction):

1. **ACL check**
   - verify `actor_id` has permission for `case_id`
   - enforce AI restrictions (AI actors may only emit `AI_*` events)

2. **Schema validation**
   - validate required payload fields by `event_type`
   - validate `payload_schema_version`

3. **Canonicalize payload JSON**
   - produce canonical UTF-8 JSON string `payload_json`

4. **Assign recorded_at**
   - set `recorded_at` inside the kernel at commit time
   - `recorded_at` is used for hashing and is the authoritative ordering timestamp

5. **Load chain context**
   - fetch the latest event for the case (by `recorded_at`, tie-broken by insertion order)
   - obtain:
     - `prev_event_hash` (nullable)
     - `previous_chain_head_hash` (nullable)
   - if no previous event exists:
     - `prev_event_hash = NULL`
     - `previous_chain_head_hash = GENESIS_CHAIN_HEAD`

6. **Compute hashes**
   - Hash inputs must be unambiguous (length-prefix each component or equivalent).
   - `event_hash = BLAKE3(sakshya:event_hash:v1 || case_id || event_type || recorded_at || actor_id || device_id || payload_json)`
   - `chain_head_hash = BLAKE3(sakshya:chain_head:v1 || previous_chain_head_hash || event_hash)`

7. **Sign (optional)**
   - if a signing key is present, sign the **chain_head_hash** (domain-separated)
   - store:
     - `signing_key_id`
     - `signature`

8. **Insert event**
   - insert a new row into `case_event_log`
   - the database blocks any future update/delete

9. **Side effects (still in transaction, still deterministic)**
   - update `cases` registry fields when relevant:
     - `CaseCreated` inserts the `cases` row
     - `CaseRenamed` updates `cases.title`
     - `StatusChanged` updates `cases.status`
   - enqueue or perform snapshot materialization

Output:
- `event_id`, `event_hash`, `chain_head_hash`

## Reference integrity (DFIR-critical)
Many DFIR records are only defensible if the system can prove what they relied on.

Kernel requirements:

- Payloads may reference:
  - objects (`object_id` / `content_hash`)
  - other events (`event_id`)
  - versions (`version_id`)
- When a payload contains references, the kernel must validate that referenced rows exist (or fail the command).
- Export construction must be policy-driven:
  - include only referenced objects/events, or include all case objects/events (profile choice)
- Verification must validate referential integrity (dangling references are a verification failure).

## Object store (CAS) integration
Objects are stored as immutable blobs.

### Storage rules
- `content_hash = BLAKE3(sakshya:object_hash:v1 || file_bytes)`
- storage path derived from hash:

```text
objects/blobs/<hh>/<full_hex_hash>
```

Where `<hh>` is the first two hex characters of `<full_hex_hash>`.

### Write rules
- Writes are **idempotent**:
  - if a blob already exists at the derived path, do not rewrite it
  - verify size/hash match before accepting
- Objects table row is append-only.

### Replacement semantics (`ObjectReplaced`)
Replacement never deletes prior evidence.

Recommended behavior:

- `ReplaceObject`:
  - appends `ObjectReplaced` referencing the prior `object_id`
  - writes the new blob and appends a new `ObjectAdded`
- Snapshots may mark the older object as superseded, but it remains addressable and exportable.

### Canonical filenames for exports
Exported object filenames must be deterministic.

Recommended rule:

```text
<safe_canonical_name>__<full_hex_hash>
```

This avoids collisions when two different objects share a human name.

## Snapshot materialization
A snapshot is a deterministic reduction of the event log.

### Reducer design
Implement a pure reducer:

- Input: ordered list of events for a case
- Output: `materialized_json` (canonical JSON)

Rules:
- event ordering is by `recorded_at`, with stable tie-break using insertion order
- corrections create new derived values; they never erase prior facts

The snapshot row stores:
- `snapshot_version` (monotonic counter)
- `snapshot_hash = BLAKE3(sakshya:snapshot_hash:v1 || materialized_json)`
- `chain_head_hash` at the time of materialization

## Version creation
A version is a checkpoint of state + history.

Process (single transaction):

1. Ensure snapshot is up to date (materialize if needed)
2. Create `case_versions` row with:
   - `snapshot_hash`
   - `chain_head_hash`
   - `parent_version_id` (optional)
   - `purpose`, `message`
3. Optional Ed25519 signature over a domain-separated message:
   - sign `sakshya:version_sig:v1 || case_id || version_id || snapshot_hash || chain_head_hash`
   - store `signing_key_id` + `signature`

Version rows are append-only.

## Deterministic export
Exports must be byte-identical for the same case+version.

### Export request vs export generation (audit trail)
Exports are derived products, but export actions should still be auditable.

Recommended behavior:

1. `RequestExport` appends an `ExportRequested` event describing:
   - `case_id`, `version_id`
   - `export_profile`
   - requested by (`actor_id`, `device_id`)
2. When export bytes are produced, append an `ExportGenerated` event describing:
   - export `seal`
   - export path
   - any included public keys (for verification)

Determinism scope:
- `export_bytes = f(case_id, version_id, export_profile)`

### Export inputs
- case registry metadata
- the chosen version row
- all events up to that version’s `chain_head_hash`
- snapshot materialized state for the version
- referenced objects (or all objects for the case, depending on policy)

### Export determinism rules
- Use canonical JSON for manifest.
- Use stable file ordering.
- Use a fixed ZIP creation policy:
  - fixed entry timestamps (e.g., 1980-01-01 00:00:00)
  - normalized permissions
  - fixed compression settings

### Export outputs
Folder structure:

- `00_MANIFEST/manifest.json`
- `00_MANIFEST/seal.txt`
- `01_INDEX/index.html`
- `02_TIMELINE/timeline.csv`
- `03_NOTES/notes.md`
- `04_OBJECTS/...`
- `05_DECISIONS/decisions.md`
- `06_VERSIONS/version.txt`

Seal recommendation:
- `seal = BLAKE3(sakshya:export_seal:v1 || manifest.json bytes)`
- store as hex in `seal.txt`

## Release recording
A release is the append-only record that a real-world handoff occurred.

Minimum release payload fields:

- `case_id`, `version_id`
- `export_seal` (or export identifier)
- `recipient` (organization/person)
- `delivery_method` (e.g., secure portal, encrypted drive)
- `released_at` (recorded by kernel as `recorded_at`; optional user-supplied `occurred_at`)

Policy expectations:

- Only `owner` may record releases.
- Releases should be signed when a signing key is available.

## Import tooling (v1)
### Bulk intake from disk
The kernel supports bulk intake via UI or CLI by repeating `AddObject` in a stable, deterministic order:

- Walk paths deterministically (lexicographic ordering of relative paths).
- For each file:
  - compute `content_hash`
  - write blob idempotently to CAS
  - append `ObjectAdded` with source metadata (original path, acquisition tool, file size, timestamps if available)

### Importing an export pack
Import is treated as **new truth** on the importing device:

1. Verify the pack first (`VerifyExportPack`).
2. Record an import marker (recommended as `MilestoneRecorded`) referencing the pack `seal`.
3. Optionally ingest the pack itself as an object (`ObjectAdded`) so the case contains the received artifact.
4. Optionally ingest selected objects from the pack into the local CAS, emitting `ObjectAdded` events whose payload records that the source was the imported pack.

Imports do not rewrite or merge foreign event logs; they record what was received and what was ingested.

## Offline verification
Verification is a kernel capability and a CLI capability.

### Verification modes
- `VerifyCase`: verify a local case (DB + local CAS).
- `VerifyExportPack`: verify an exported ZIP without any database.

Checks:
- recompute and validate each `event_hash`
- recompute chain head and compare to stored values
- verify snapshot hash
- verify object content hashes against CAS or export
- verify signatures (if keys available)

Output schema:

```json
{
  "status": "ok|broken",
  "first_error": "...",
  "missing_objects": [],
  "signature_status": {}
}
```

## Error model
Kernel returns typed, non-ambiguous errors:

- `AclDenied`
- `InvalidEventType`
- `InvalidPayload`
- `CanonicalizationFailed`
- `HashMismatch`
- `ReferenceNotFound`
- `ObjectMissing`
- `ExportSealMismatch`
- `ExportPackInvalid`
- `KeyNotFound`
- `SignatureInvalid`
- `DatabaseInvariantBroken`

All errors include enough context to diagnose without leaking sensitive content.
