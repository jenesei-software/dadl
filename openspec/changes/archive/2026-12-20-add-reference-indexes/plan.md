# Plan

## Approach

1. Add reference index SQL helper and append to create_table/add_column DDL.
2. Ensure AlterField reference indexes idempotently in apply_plan_inner.
3. Add PostgreSQL integration test for initial/added reference indexes.
4. Update docs/data-engine.md and docs/roadmap.md.

## Affected files

- `crates/dadl-data-postgres/src/ddl.rs`
- `crates/dadl-data-postgres/src/storage.rs`
- `crates/dadl-data-postgres/tests/postgres_conformance.rs`
- `docs/data-engine.md`, `docs/roadmap.md`

## Documentation impact

- `docs/data-engine.md`: auto indexes on reference columns; field masking runtime note.
- `docs/roadmap.md`: D-03 reference indexes done; field masking optional.

## Decisions and alternatives

- Automatic reference indexes only (unique constraints already indexed); no generic
  model index DSL yet (future).
- Idempotent IF NOT EXISTS keeps reruns/migrations safe; deterministic name via
  existing truncation/hash helper.

## Compatibility, risks, rollback

- Additive DDL; existing schema tests must adapt only if exact SQL strings asserted.
- Index creation increases storage writes/maintenance (expected tradeoff).
- Rollback: remove helper/calls/test/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/website test` and build
- OpenSpec/SDD checks
