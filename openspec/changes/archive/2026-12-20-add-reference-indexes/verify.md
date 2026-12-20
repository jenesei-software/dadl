# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data-postgres/src/ddl.rs, crates/dadl-data-postgres/src/storage.rs, crates/dadl-data-postgres/tests/postgres_conformance.rs, docs/data-engine.md, docs/roadmap.md

Planning fingerprint: `sha256:d334acf080d7c6dee016f9d22db8494a1cd736a76727f654e5cbbc9c015b7ce6`

Implementation fingerprint: `sha256:082c7b6fe3a75530f9092d60b990db0d40aa243956235739088236c6f45ffb6b`

## Acceptance criteria

- [x] Postgres DDL creates deterministic idempotent reference-column indexes for initial table, added reference field, and reference alterations - evidence: `create_reference_index_sql` emitted in `create_table_sql`/`add_column_sql` and `apply_plan_inner` AlterField; DDL unit test `creates_reference_indexes`; PostgreSQL test `postgres_reference_columns_have_indexes` verifies initial and v2 added reference indexes via `pg_indexes`.
- [x] Non-reference/computed fields not auto-indexed and existing DDL/migration semantics preserved - evidence: DDL test asserts scalar field has no CREATE INDEX; full workspace tests with PostgreSQL pass.
- [x] Docs/roadmap updated; checks pass - evidence: docs data-engine/roadmap and checks below.

## OpenSpec scenarios

### dadl-data-postgres-schema

- [x] Reference column indexes / Initial and added reference fields are indexed - evidence: `postgres_reference_columns_have_indexes` queries `pg_indexes` for `user.role` then added `user.backup_role`.
- [x] Reference column indexes / Non-reference and computed fields are not indexed - evidence: DDL unit test scalar field no index; existing planner/DLL tests pass unchanged.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (postgres_conformance 16 tests incl. reference indexes, DDL unit test)
- `pnpm --dir apps/website test`: 13 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-reference-indexes --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Unique constraint indexes already exist; reference indexes only for non-computed reference fields with targets. Field-masking SELECT pushdown remains optional.

## Residual gaps

- Field-masking SELECT pushdown and index rename naming after rename remain future refinements; D-02/D-04/D-06 and remaining backlog remain.
