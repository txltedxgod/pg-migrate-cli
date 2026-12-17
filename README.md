# pg-migrate-cli

[English](README.md) · [Українська](README.uk.md)

[![CI](https://github.com/txltedxgod/pg-migrate-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/txltedxgod/pg-migrate-cli/actions/workflows/ci.yml)
![License: MIT](https://img.shields.io/badge/License-MIT-3DA639.svg)

Transactional PostgreSQL schema migration CLI in **Rust** (`sqlx 0.8`, `clap`) with SHA-256 checksum verification (`_schema_migrations` table) and up/down/status/create subcommands.

## Highlights

- **Per-migration transactions** — runs each `.up.sql` / `.down.sql` inside a PostgreSQL transaction.
- **SHA-256 checksum guard** — detects modified migration files against `_schema_migrations`.
- **Offline `create`** — generates timestamped `.up.sql` / `.down.sql` pairs without requiring `DATABASE_URL`.

---

## Architecture

```mermaid
flowchart LR
    CLI[src/cli.rs] --> MIG[src/migrator.rs]
    MIG --> CHK[src/checksum.rs SHA-256]
    MIG -->|sqlx 0.8| PG[(PostgreSQL)]
```

## Project layout

```text
Cargo.toml
examples/ (migrations)
src/ (checksum.rs, cli.rs, main.rs, migrator.rs)
```

## Quick start

```bash
cargo run -- create add_users
```

## Testing

```bash
cargo test --all
```

## License

[MIT](LICENSE)
