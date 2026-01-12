# SĀKSHYA — Postgres Migrations

## Overview
These migrations define the **cloud platform database schema** for SĀKSHYA services.

The local offline kernel uses **SQLite** (see `crates/sakshya-kernel/src/db/schema.rs`).  
The cloud services use **Postgres** for multi-tenant, shared state.

## Migration files

| File | Description |
|------|-------------|
| `00001_platform_core.sql` | Tenants, users, permissions, audit events, usage records, API keys |
| `00002_workflows_approvals.sql` | Workflows, runs, steps, approvals (HITL), approval audit |
| `00003_agents_memory.sql` | Agent runs, steps, tool calls, feedback, memory indexes, chunks, citations, provenance |
| `00004_jobs_artifacts.sql` | Background jobs, job logs, artifacts, artifact provenance |
| `00005_case_sync.sql` | Cloud replicas of local kernel data (cases, events, objects, versions, exports, releases) |

## Running migrations

### With sqlx-cli
```bash
# Install sqlx-cli if needed
cargo install sqlx-cli --no-default-features --features postgres

# Set DATABASE_URL
export DATABASE_URL="postgres://user:pass@localhost:5432/sakshya"

# Run migrations
sqlx migrate run --source ./migrations
```

### Manual execution
```bash
psql $DATABASE_URL -f migrations/00001_platform_core.sql
psql $DATABASE_URL -f migrations/00002_workflows_approvals.sql
psql $DATABASE_URL -f migrations/00003_agents_memory.sql
psql $DATABASE_URL -f migrations/00004_jobs_artifacts.sql
psql $DATABASE_URL -f migrations/00005_case_sync.sql
```

## Design principles

### Append-only tables
Tables representing immutable audit/truth data use Postgres rules to prevent updates/deletes:
- `audit_events`
- `approval_audit`

### ID conventions
- All IDs are ULIDs stored as `TEXT`
- Timestamps are `TIMESTAMPTZ` (UTC)
- Hashes are hex-encoded `TEXT` (for readability in cloud context)
- JSON payloads use `JSONB`

### Multi-tenancy
All tables include `tenant_id` with foreign key to `tenants` table.  
Indexes are designed for tenant-scoped queries.

### Sync model
The `synced_*` tables in `00005_case_sync.sql` are **cloud replicas** of local kernel data.  
They are populated by sync operations from local SQLite databases.  
The local kernel remains the **source of truth** for case data.

## References
- Local SQLite schema: `crates/sakshya-kernel/src/db/schema.rs`
- Database design doc: `preplanning/database_design/database design.md`
- Platform architecture: `preplanning/architecture/components.md`
