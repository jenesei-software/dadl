# Tasks

## 1. Implementation

- [x] 1.1 Add reference-column index DDL/migration handling and PostgreSQL test; verification: `cargo test -p dadl-data-postgres` passes with test DB.

## 2. Documentation

- [x] 2.1 Update `docs/data-engine.md`, `docs/roadmap.md` for D-03 indexes; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
