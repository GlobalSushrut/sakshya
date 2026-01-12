# Documentation

This folder contains the public documentation for the SĀKSHYA project.

## Getting Started (Docker)

1. Copy env template:

```bash
cp .env.example .env
```

2. Start the stack:

```bash
make up
```

3. Open:

- UI: http://localhost:3001
- Kernel API: http://localhost:3006

## Demo Mode

Demo mode is controlled by:

- `NEXT_PUBLIC_DEMO_MODE` (default in `.env.example`: `1`)

When enabled:

- `/login` shows a **Continue as Guest** button.
- If there are **no cases**, the UI will auto-create a default **Demo Case: Getting Started**.

See `demo-mode.md`.

## Development

- `development.md` covers local dev (without Docker), environment variables, and troubleshooting.

## Architecture

- `architecture.md` provides a high-level overview of the kernel + API + UI.

## Legacy / Research Docs

Older long-form docs are kept for reference under `archive/docs_legacy/`.
