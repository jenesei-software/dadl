# Tasks

## 1. Implementation

- [x] 1.1 Add `dadl migrate` command, backfill parsing, plan preview/apply output and PostgreSQL CLI test; verification: `cargo test -p dadl-cli --test migrate_cli` passes with test DB.

## 2. Documentation

- [x] 2.1 Update `docs/devtools.md`, `docs/runtime.md`, `docs/roadmap.md`; verification: docs match CLI behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
