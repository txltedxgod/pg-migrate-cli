# pg-migrate-cli

[English](README.md) · [Українська](README.uk.md)

[![CI](https://github.com/txltedxgod/pg-migrate-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/txltedxgod/pg-migrate-cli/actions/workflows/ci.yml)
![License: MIT](https://img.shields.io/badge/License-MIT-3DA639.svg)

Транзакційний CLI-інструмент міграцій схем PostgreSQL на **Rust** (`sqlx 0.8`, `clap`) із перевіркою контрольних сум SHA-256 (`_schema_migrations`) та командами up/down/status/create.

## Ключові особливості

- **Виконання в транзакціях** — кожна міграція `.up.sql` / `.down.sql` виконується в окремій транзакції PostgreSQL.
- **Контроль SHA-256** — звіряє геші файлів міграцій із таблицею `_schema_migrations`.
- **Офлайн `create`** — створює пару `.up.sql` / `.down.sql` із часовою міткою без підключення до БД.

---

## Архітектура

```mermaid
flowchart LR
    CLI[src/cli.rs] --> MIG[src/migrator.rs]
    MIG --> CHK[src/checksum.rs SHA-256]
    MIG -->|sqlx 0.8| PG[(PostgreSQL)]
```

## Структура проєкту

```text
Cargo.toml
examples/ (migrations)
src/ (checksum.rs, cli.rs, main.rs, migrator.rs)
```

## Швидкий старт

```bash
cargo run -- create add_users
```

## Тестування

```bash
cargo test --all
```

## Ліцензія

[MIT](LICENSE)
