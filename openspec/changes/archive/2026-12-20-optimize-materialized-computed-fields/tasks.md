# Tasks

## 1. Implementation

- [x] 1.1 Add incremental affected-record materialized recomputation in dadl-data adapters with tests; verification: memory/PostgreSQL materialized tests pass and unrelated sentinel row is untouched.
- [x] 1.2 Use stored materialized columns in PostgreSQL query pushdown with filter/sort test; verification: PostgreSQL materialized query test passes.

## 2. Documentation

- [x] 2.1 Update `docs/data-engine.md`, `docs/roadmap.md`; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md/fingerprints; verification: all pass.
