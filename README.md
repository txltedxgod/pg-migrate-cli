# pg-migrate-cli

[English](README.md) · [Українська](README.uk.md)

> Fast, transactional database schema migration CLI for **PostgreSQL** written in **Rust**.

[![Rust](https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust)](https://rust-lang.org)
[![SQLx](https://img.shields.io/badge/Database-SQLx-336791?style=flat-square&logo=postgresql)](https://github.com/launchbadge/sqlx)
[![License](https://img.shields.io/badge/License-MIT-blue?style=flat-square)](LICENSE)

`#database-migrations` `#postgresql` `#rust` `#sqlx` `#devops` `#cli` `#schema-management`

---

## Features

- **Transactional Execution:** Each migration runs inside a PostgreSQL transaction (`BEGIN ... COMMIT`).
- **Checksum Verification:** Computes and verifies SHA-256 hashes of `.up.sql` files against `_schema_migrations` to detect modified migrations.
- **Rollback Support:** Pairs `.up.sql` and `.down.sql` scripts for forward upgrades and rollbacks.
- **CI/CD Friendly:** Supports `--url` or `DATABASE_URL` and exits with a non-zero code on checksum mismatches or SQL errors.
- **Offline Migration Generation:** `create` generates timestamped `.up.sql` and `.down.sql` files without requiring a database connection.

## Quick Start

```bash
# 1. Create a new migration pair (no DATABASE_URL required)
cargo run -- create add_organization_table

# 2. Run pending migrations
export DATABASE_URL="postgres://postgres:secret@localhost:5432/appdb"
cargo run -- --dir ./examples/migrations up

# 3. Check migration status
cargo run -- --dir ./examples/migrations status

# 4. Roll back the latest migration
cargo run -- --dir ./examples/migrations down
```

### Example Output

```text
$ pg-migrate create add_organization_table
✔ Created migration pair:
  ./migrations/20260401120000_add_organization_table.up.sql
  ./migrations/20260401120000_add_organization_table.down.sql

$ pg-migrate --dir ./examples/migrations status

── Migration Status ──
  [             1] create_users                   [PENDING]

$ pg-migrate --dir ./examples/migrations up
🚀 Running pending forward migrations...
  Applying [1] create_users ... OK
✔ Successfully applied 1 migrations.
```

## Build & Test

```bash
cargo build --release
cargo test
```

## License

[MIT](LICENSE)
