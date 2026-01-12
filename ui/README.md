# UI (Next.js)

This folder contains the SĀKSHYA user interface built with Next.js.

## Run (recommended)

Run the full stack from the repo root:

```bash
cp .env.example .env
make up
```

Open:

- UI: http://localhost:3001

## Local development

From the repo root:

```bash
make ui-dev
```

## Configuration

- `NEXT_PUBLIC_KERNEL_API_URL` controls where the UI calls the kernel-api (default: `http://localhost:3006`).
- `NEXT_PUBLIC_DEMO_MODE` enables demo UX (guest login button + demo case bootstrap).
- `NEXT_PUBLIC_DISABLE_AUTH` fully bypasses UI auth/session locking.

Note: `NEXT_PUBLIC_*` variables are bundled at build time. If you change them and are running via Docker, rebuild with `make up`.

## More docs

See `../docs/README.md`.
