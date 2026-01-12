# SĀKSHYA

**Tamper-evident, offline-first evidence ledger for DFIR, legal, and compliance investigations.**

SĀKSHYA (Sanskrit: साक्ष्य, "evidence/proof") is an offline-first, append-only case management system that produces cryptographically verifiable evidence packs suitable for legal proceedings and regulatory compliance.

## Features

- **Append-only event log**: Every action is recorded as an immutable event with BLAKE3 hash chain
- **Content-addressed storage**: Files are stored by hash, ensuring deduplication and integrity
- **Offline-first**: All operations work without network connectivity
- **Deterministic exports**: Same case + version = byte-identical export pack
- **Chain-of-custody**: Full audit trail of who did what, when, on which device
- **Optional signatures**: Ed25519 signatures for non-repudiation
- **Version checkpoints**: Create named versions for review, approval, and handoff
- **Verifiable exports**: ZIP packages with cryptographic seals for third-party verification
- **Release tracking**: Record handoffs to counsel, clients, or regulators

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                         CLI / UI                            │
├─────────────────────────────────────────────────────────────┤
│                      Kernel (Rust)                          │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────────────┐  │
│  │  Commands   │  │   Queries   │  │    Verification     │  │
│  │  - Case     │  │  - List     │  │  - Chain integrity  │  │
│  │  - Note     │  │  - Timeline │  │  - Object integrity │  │
│  │  - Object   │  │  - Snapshot │  │  - Export verify    │  │
│  │  - Version  │  │             │  │                     │  │
│  │  - Export   │  │             │  │                     │  │
│  │  - Release  │  │             │  │                     │  │
│  └─────────────┘  └─────────────┘  └─────────────────────┘  │
├─────────────────────────────────────────────────────────────┤
│  ┌─────────────────────────┐  ┌───────────────────────────┐ │
│  │   SQLite (append-only)  │  │  Object Store (CAS)       │ │
│  │   - Events with triggers│  │  - BLAKE3 content hash    │ │
│  │   - Versions & releases │  │  - Sharded directories    │ │
│  └─────────────────────────┘  └───────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

## Quick Start (Docker)

```bash
cp .env.example .env
make up
```

Open:

- UI: http://localhost:3001
- Kernel API: http://localhost:3006

Demo mode (enabled by default in `.env.example`):

- `NEXT_PUBLIC_DEMO_MODE=1` shows a **Continue as Guest** option on `/login`.
- If there are no cases, the UI auto-creates **Demo Case: Getting Started**.

Data is persisted under `./runtime/` (SQLite DB + object store + exports).

## Quick Start (CLI)

```bash
cargo build --release
./target/release/sakshya --help
```

## CLI Commands

| Command | Description |
|---------|-------------|
| `init` | Initialize database and object store |
| `case create` | Create a new case |
| `case list` | List all cases |
| `case show` | Show case details |
| `note add` | Add a note to a case |
| `object add` | Add a file to a case |
| `communication add` | Record a communication |
| `milestone add` | Record a milestone |
| `snapshot show` | Show current case state |
| `timeline` | Show event timeline |
| `verify` | Verify case integrity |
| `version create` | Create a version checkpoint |
| `version list` | List versions for a case |
| `export generate` | Generate export pack |
| `export verify` | Verify export pack |
| `export release` | Record release/handoff |

## Project Structure

```
SĀKSHYA/
├── Cargo.toml              # Workspace configuration
├── README.md               # This file
├── crates/
│   ├── sakshya-types/      # Core types: IDs, hashes, signatures, events
│   │   └── src/
│   │       ├── id.rs       # ULID-based typed identifiers
│   │       ├── time.rs     # RFC 3339 timestamps
│   │       ├── crypto.rs   # BLAKE3 + Ed25519
│   │       ├── canonical.rs # RFC 8785 canonical JSON
│   │       └── event.rs    # Event types and payloads
│   │
│   ├── sakshya-kernel/     # Kernel: DB, commands, queries, verification
│   │   └── src/
│   │       ├── db/         # SQLite with append-only triggers
│   │       ├── commands/   # Case, Note, Object, Version, Release
│   │       ├── queries/    # List, timeline, snapshot
│   │       ├── export.rs   # Deterministic ZIP generation
│   │       ├── snapshot.rs # State materialization
│   │       └── verification.rs # Integrity checks
│   │
│   └── sakshya-cli/        # Command-line interface
│       └── src/main.rs     # Full CLI with all commands
│
└── preplanning/            # Design specifications
    ├── architecture/       # System architecture
    ├── kernel_design/      # Kernel design
    ├── database_design/    # SQLite schema
    ├── ui_ux/             # UI/UX specifications
    └── theory/            # Theoretical foundations
```

## Core Concepts

### Case
A bounded container for all evidence and events related to an investigation. Each case has its own independent hash chain.

### Event
An immutable record of an action. Events form a hash chain where each event includes the hash of the previous event, ensuring tamper-evidence.

**Event Types:**
- `CaseCreated` - Case initialization
- `NoteAdded` / `NoteCorrected` - Investigation notes
- `ObjectAdded` / `ObjectReplaced` - Evidence files
- `CommunicationRecorded` - Emails, calls, meetings
- `MilestoneRecorded` - Key decisions and outcomes
- `VersionCreated` - Checkpoint creation
- `ReleaseRecorded` - Handoff to third party

### Object
A content-addressed file stored in the object store. Files are identified by their BLAKE3 hash, ensuring automatic deduplication and integrity verification.

### Version
A checkpoint capturing the case state at a point in time. Versions form a chain (each version references its parent) and include a snapshot hash for verification.

### Export
A deterministic, verifiable ZIP package containing:
- `manifest.json` - Metadata and file hashes
- `events.json` - All events in canonical JSON
- `snapshot.json` - Current state snapshot
- `objects/` - Evidence files (for full exports)

The export seal hash is deterministic: the same case data always produces the same seal.

### Release
A record that a specific export was delivered to a recipient (counsel, client, regulator). Includes recipient, method, and optional reference number.

## Cryptographic Guarantees

| Component | Algorithm | Purpose |
|-----------|-----------|---------|
| Hashing | BLAKE3 | Fast, secure hashing with domain separation |
| Signatures | Ed25519 | Optional event signing for non-repudiation |
| Serialization | RFC 8785 | Deterministic JSON for reproducible hashes |
| IDs | ULID | Sortable, unique identifiers |

### Domain Separation
All hashes use domain separation prefixes:
- `sakshya.event.v1:` - Event hashes
- `sakshya.object.v1:` - Object content hashes
- `sakshya.snapshot.v1:` - Snapshot hashes
- `sakshya.export.v1:` - Export seal hashes

## Testing

```bash
# Run all tests (43 unit tests + 6 integration tests)
cargo test

# Run integration tests only
cargo test --test integration_tests

# Run with verbose output
cargo test -- --nocapture
```

## Environment Variables

Most settings are configured via `.env` (see `.env.example`).

| Variable | Description |
|----------|-------------|
| `NEXT_PUBLIC_KERNEL_API_URL` | UI → kernel-api base URL |
| `NEXT_PUBLIC_DEMO_MODE` | Enable demo UX (guest login + demo case bootstrap) |
| `NEXT_PUBLIC_DISABLE_AUTH` | Fully bypass UI auth/session lock |
| `UI_PORT` | Host port for the UI container (default `3001`) |
| `KERNEL_API_BIND_ADDR` | kernel-api bind address |
| `SAKSHYA_DB_PATH` | SQLite DB path |
| `SAKSHYA_OBJECTS_PATH` | Object store path |
| `SAKSHYA_EXPORTS_PATH` | Export output path |
| `SAKSHYA_TENANT` | Default tenant ID |
| `SAKSHYA_ACTOR` | Default actor ID |
| `SAKSHYA_DEVICE` | Default device ID |
| `RUST_LOG` | Logging level/filter (e.g., `info`, `debug`) |

## Security Considerations

- **Append-only enforcement**: SQLite triggers prevent UPDATE/DELETE on event tables
- **Hash chain verification**: Each event's hash includes the previous event's hash
- **Content integrity**: Objects are verified against their BLAKE3 hash on retrieval
- **Deterministic exports**: Same input always produces same output (byte-identical)
- **No network required**: All operations are local; sync is explicit

## Use Cases

- **Digital Forensics**: Chain-of-custody for evidence in legal proceedings
- **Incident Response**: Tamper-evident timeline of security incidents
- **Compliance**: Audit trail for regulatory investigations
- **Legal Discovery**: Verifiable evidence packages for counsel
- **Internal Investigations**: HR, fraud, policy violations

## Documentation

- **[Docs](docs/README.md)** - Developer docs (Docker, demo mode, architecture, API)
- Legacy long-form docs are kept in `archive/docs_legacy/`

## License

Apache License 2.0

See `LICENSE` and `NOTICE`.
