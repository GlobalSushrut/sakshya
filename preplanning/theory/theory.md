# Universal CaseBook — Theory

## Purpose
Universal CaseBook is a **case-bound, append-only, offline-first memory primitive** that produces a **provable timeline** of human and AI actions. It is designed to be small, stable, and auditable.

The system is built around one idea:

- Truth is an **append-only log of facts**.
- Everything else (current state, views, exports) is **deterministically derived** from that log.

This yields a system that is:

- **Tamper-evident** (hash chains + optional signatures)
- **Portable** (deterministic export)
- **Offline-authoritative** (SQLite + local object store)
- **Boring** (few concepts, fixed event types, minimal surface area)

## Foundational Laws (invariants)
These are not “guidelines”; they are the invariants enforced by kernel + database constraints/triggers + tests.

### LAW 1 — Case binding
Nothing exists outside a Case.

- Every fact and artifact must include a `case_id`.
- This prevents “orphan truth” and guarantees exportability.

### LAW 2 — Append-only truth
History is never rewritten.

- No `UPDATE`/`DELETE` of: events, objects, versions, releases.
- Corrections are represented as **new events** that reference the prior fact.

### LAW 3 — Canonical form
Truth must be stable.

- Payload JSON must be canonicalized.
- Filenames must be deterministic.
- Hashes must be reproducible.

### LAW 4 — Deterministic export
Same case + same version ⇒ byte-identical export.

- Export output (files + ordering + ZIP metadata) is deterministic.

### LAW 5 — Proof-ready
Trust must be verifiable offline.

- Hash chain verifies log integrity.
- Optional Ed25519 signatures verify actor provenance.

### LAW 6 — Offline authority
Local truth comes first.

- SQLite file + local CAS store is the source of truth.
- Cloud is replication only (later), never an authority.

## Core model (concept semantics)
These concepts form the stable vocabulary of the system.

### Case
A Case is a container for truth.

- A case is the unit of export, verification, and audit.
- A case can be “open/closed/archived”, but not deleted in normal operation.

### Event
An Event is an append-only fact.

- Events are the *only* way truth changes.
- Each event has a canonical JSON payload.
- Each event is hashed and included in a per-case hash chain.

**Key property**: events are immutable once committed.

### Object
An Object is an immutable blob (file, image, message attachment, etc.).

- Objects are stored in a content-addressed store (CAS).
- Objects are referenced from the event log and/or materialized state.

### Snapshot
A Snapshot is a **materialized** (derived) representation of a Case’s current state.

- Snapshots exist for performance and UI convenience.
- Snapshots are deterministic outputs of the event reducer.
- Snapshots are hashed so they can be verified.

### Version
A Version is a professional checkpoint.

- Versions point to a snapshot hash + chain head hash.
- Versions support signatures.
- Versions are immutable (append-only table).

### Release
A Release is an external handoff record.

- A release ties a version to a target/method/reference.
- Releases are immutable.

### Dictionary
A Dictionary is stable memory captured as events.

- Notes and decisions are not special DB tables; they are event payloads.
- This keeps the core schema stable and audit-friendly.

### Export
An Export is an evidence pack.

- It includes a manifest, a timeline, objects, and human-readable views.
- It is deterministic so a third party can reproduce hashes and verify offline.

## Why append-only + snapshots (event sourcing, but boring)
The system is essentially a case-scoped event log plus deterministic derivations.

- **Log** = the authoritative record of what happened.
- **Snapshot** = the authoritative record of what the log *means* at a point in time.

This separation provides:

- **Auditability**: history can’t be rewritten.
- **Debuggability**: you can replay events to reproduce state.
- **Portability**: export is just log + blobs + derived views.
- **Proof**: integrity is verifiable by recomputing hashes.

## Canonical JSON (determinism contract)
Canonicalization ensures the same semantic content yields the same bytes.

The system uses a strict canonical JSON policy consistent with **RFC 8785 (JSON Canonicalization Scheme)**:

- UTF-8 encoding
- Object keys sorted lexicographically (byte order)
- No insignificant whitespace
- Deterministic number formatting
- No NaN/Infinity

**Kernel rule**: only canonical JSON bytes are written to `payload_json`.

## Tamper evidence: hash chain + signatures
### Hashes
BLAKE3 is used for:

- event hashes
- chain heads
- snapshot hashes
- object content hashes
- export seals

BLAKE3 output is always 32 bytes.

### Hash chain semantics
Each case maintains a single chain head.

- `event_hash` binds the event’s canonical payload + metadata.
- `chain_head_hash` binds the entire event history of the case.

Tampering detection is straightforward:

- If any event payload changes, its `event_hash` changes.
- That changes the `chain_head_hash` for all following events.
- Verification recomputes the chain and detects the first break.

### Signatures (optional, first-class)
Ed25519 signatures provide provenance.

- Events and versions may include `signing_key_id` and `signature`.
- Verification checks signatures using exported or locally known public keys.

## Correction model
Because history cannot be rewritten:

- A correction is represented as a new event (e.g., `NoteCorrected`) that references the prior note/event.
- The snapshot reducer applies the correction rule deterministically.
- Exports show both the original and the correction.

## Offline-first: authority and replication
The local device stores authoritative truth:

- SQLite is the authoritative log.
- The CAS is the authoritative object store.

Replication (later) is implemented as:

- hash-addressed event transfer
- append-only merges
- conflict-free because events are immutable and identity is content-bound

No future sync should require rewriting history or changing the core schema.
