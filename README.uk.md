# pg-migrate-cli

[English](README.md) · [Українська](README.uk.md)

> Швидкий CLI-інструмент для транзакційних міграцій схем бази даних **PostgreSQL**, написаний на **Rust**.

[![Rust](https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust)](https://rust-lang.org)
[![SQLx](https://img.shields.io/badge/Database-SQLx-336791?style=flat-square&logo=postgresql)](https://github.com/launchbadge/sqlx)
[![License](https://img.shields.io/badge/License-MIT-blue?style=flat-square)](LICENSE)

`#database-migrations` `#postgresql` `#rust` `#sqlx` `#devops` `#cli` `#schema-management`

---

## Можливості

- **Виконання в транзакціях:** Кожна міграція виконується в окремій транзакції PostgreSQL (`BEGIN ... COMMIT`).
- **Перевірка контрольних сум:** Обчислює та звіряє SHA-256 геші файлів `.up.sql` із таблицею `_schema_migrations`, щоб виявляти змінені міграції.
- **Підтримка відкату:** Використовує пари файлів `.up.sql` та `.down.sql` для накату й відкату змін.
- **Готовність до CI/CD:** Приймає підключення через `--url` або змінну середовища `DATABASE_URL` і повертає ненульовий код виходу в разі помилки контрольної суми чи SQL.
- **Офлайн-генерація файлів:** Команда `create` створює пару `.up.sql` та `.down.sql` із часовою міткою без підключення до бази даних.

## Швидкий старт

```bash
# 1. Створити нову пару файлів міграції (DATABASE_URL не потрібен)
cargo run -- create add_organization_table

# 2. Застосувати нові міграції
export DATABASE_URL="postgres://postgres:secret@localhost:5432/appdb"
cargo run -- --dir ./examples/migrations up

# 3. Перевірити статус міграцій
cargo run -- --dir ./examples/migrations status

# 4. Відкотити останню застосовану міграцію
cargo run -- --dir ./examples/migrations down
```

### Приклад виводу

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

## Збірка та тестування

```bash
cargo build --release
cargo test
```

## Ліцензія

[MIT](LICENSE)
