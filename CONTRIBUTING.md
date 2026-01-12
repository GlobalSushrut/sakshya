# Contributing

Thanks for your interest in contributing to SĀKSHYA.

## Quick start

### Run the stack

```bash
cp .env.example .env
make up
```

- UI: http://localhost:3001
- Kernel API: http://localhost:3006

### Run tests

```bash
cargo test
```

UI lint:

```bash
cd ui
npm run lint
```

## Development workflow

- Create a branch for your change
- Keep PRs focused (one feature/fix)
- Add/update tests where possible
- Update documentation when behavior changes

## Reporting issues

- Use GitHub Issues (or your hosting equivalent)
- Include steps to reproduce, logs, and OS/runtime details

## Security issues

Please follow `SECURITY.md`.

## License

By contributing, you agree that your contributions will be licensed under the Apache License 2.0.
