# Development

## Prerequisites

- Docker + Docker Compose
- GNU Make

Optional (for running without Docker):

- Rust toolchain
- Node.js (see `ui/package.json`)

## Run the stack (recommended)

```bash
cp .env.example .env
make up
```

Open:

- UI: http://localhost:3001
- Kernel API: http://localhost:3006

## Common commands

- `make up` - Build + start (detached)
- `make down` - Stop
- `make logs` - Tail logs
- `make ps` - Show container status
- `make restart` - Restart containers

## Local development (no Docker)

### kernel-api

```bash
make kernel-api-dev
```

### UI

```bash
make ui-dev
```

Then open the dev server URL printed by Next.js.

## Environment variables

These are defined in `.env.example`.

### UI

- `NEXT_PUBLIC_KERNEL_API_URL` - URL for the kernel-api
- `NEXT_PUBLIC_DEMO_MODE` - Enables demo-only UX (guest button + demo case bootstrap)
- `NEXT_PUBLIC_DISABLE_AUTH` - Fully bypass UI auth/session lock
- `UI_PORT` - Host port for the UI container (defaults to `3001`)

### kernel-api

- `KERNEL_API_BIND_ADDR` - Bind address (Docker uses `0.0.0.0:3006`)
- `SAKSHYA_DB_PATH` - SQLite path
- `SAKSHYA_OBJECTS_PATH` - Object store path
- `SAKSHYA_EXPORTS_PATH` - Export output path
- `SAKSHYA_TENANT` / `SAKSHYA_ACTOR` / `SAKSHYA_DEVICE` - Optional fixed IDs
- `RUST_LOG` - Logging filter

## Troubleshooting

### UI is still using old env values

Because the UI reads `NEXT_PUBLIC_*` env variables at build time, changing `.env` requires rebuilding the UI image:

```bash
make up
```

### Port already in use

Change the host UI port:

```bash
UI_PORT=3005
```
