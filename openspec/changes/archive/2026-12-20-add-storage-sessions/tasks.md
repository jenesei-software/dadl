# Tasks

## 1. Implementation

- [x] 1.1 Add `StoragePort::open_session` default and Postgres implementation; verification: `cargo test -p dadl-data -p dadl-data-postgres` passes.
- [x] 1.2 Add Runtime `StorageLease`/session routing in all handlers/schema_state and concurrency/fallback tests; verification: `cargo test -p dadl-runtime` passes (with test DB).

## 2. Documentation

- [x] 2.1 Update `docs/runtime.md`, `docs/data-engine.md`, `docs/roadmap.md` for storage sessions/D-01 done; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
