# Architecture

SĀKSHYA is an **offline-first**, **append-only** case + evidence system.

At a high level:

```
UI (Next.js)  ->  kernel-api (Axum)  ->  kernel (Rust)  ->  SQLite + Object Store
```

## Components

### Kernel (Rust)

The kernel is the source of truth for case state.

- **Append-only event log** stored in SQLite
- **Content-addressed object store** for evidence files
- Commands + queries to mutate and read case state

Code:

- `crates/sakshya-kernel/`
- `crates/sakshya-types/`

### kernel-api (Rust service)

A local HTTP API wrapper around the kernel.

- Serves the UI
- Handles uploads/downloads
- Exposes case/event/object/version/export endpoints

Code:

- `services/kernel-api/`

### UI (Next.js)

A single-user (local) UI intended to run against the local kernel-api.

Code:

- `ui/`

## Data model (conceptual)

- **Case**: container for an investigation
- **Event**: immutable record of an action; events form a hash chain
- **Object**: evidence file stored by content hash (CAS)
- **Version**: checkpoint of a case state
- **Export**: deterministic package of a case/version for sharing
- **Release**: record of export handoff to third party

## Persistence

When using Docker Compose, kernel state is persisted under `./runtime/`:

- `./runtime/sakshya.db`
- `./runtime/objects/`
- `./runtime/exports/`
