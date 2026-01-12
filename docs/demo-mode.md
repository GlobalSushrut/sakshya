# Demo Mode

Demo mode is a **UI-focused** convenience for demos and evaluation.

When enabled:

- The login page (`/login`) shows a **Continue as Guest** button.
- If there are **no cases**, the UI auto-creates a default case: **Demo Case: Getting Started**.

## Configuration

Demo behavior is controlled via environment variables:

- `NEXT_PUBLIC_DEMO_MODE`
- `NEXT_PUBLIC_DISABLE_AUTH`

**Recommended demo settings** (shows login page + guest option):

```bash
NEXT_PUBLIC_DEMO_MODE=1
NEXT_PUBLIC_DISABLE_AUTH=0
```

**Full bypass / kiosk mode** (skips login entirely):

```bash
NEXT_PUBLIC_DEMO_MODE=0
NEXT_PUBLIC_DISABLE_AUTH=1
```

## Important: build-time env

`NEXT_PUBLIC_*` variables are bundled into the Next.js build.

If you change these values, rebuild the UI image:

```bash
make up
```

## Resetting demo data

When running with Docker, data is persisted under `./runtime/` (SQLite database + object store).

To reset to a clean demo state:

- Stop the stack: `make down`
- Remove `./runtime/` (or at least `./runtime/sakshya.db` and `./runtime/objects`)
- Start again: `make up`
