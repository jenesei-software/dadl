# Plan

## Approach

1. Model/analyzer: `materialized` flag, helper methods, validation/canonical JSON.
2. Data engine: capability field, planner physical-column/migration changes,
   materialized evaluator, memory adapter storage/recompute/migration.
3. PostgreSQL adapter: physical-column DDL/writes/reads/schema_objects, recompute
   helper with same-transaction rollback behavior, migration recompute/backfill.
4. Runtime: omit computed fields from record JSON `fields`; docs/tests.

## Affected files

- `crates/dadl-model/src/lib.rs`, `crates/dadl-analyzer/src/lib.rs`
- `crates/dadl-data/src/{capabilities,expression,memory,schema_planner}.rs`
- `crates/dadl-data-postgres/src/{ddl,sql,storage}.rs`
- `crates/dadl-runtime/src/json.rs`, `crates/dadl-runtime/src/api.rs`
- tests under `crates/dadl-model`, `dadl-analyzer`, `dadl-data`, `dadl-data-postgres`, `dadl-runtime`
- `docs/data-engine.md`, `docs/roadmap.md`

## Documentation impact

- `docs/data-engine.md` §8: implementation status/behavior of materialized fields.
- `docs/roadmap.md`: D-02 implementation done; incremental optimization note.

## Decisions and alternatives

- Full model-wide materialized recompute after mutations/migrations is simple,
  deterministic, handles reference chains/missing targets and rollback; incremental
  dependency invalidation can replace it later without changing the contract.
- Keep runtime expression evaluation and existing query pushdown; physical columns
  are storage cache + future pushdown source.

## Compatibility, risks, rollback

- Additive model property/capability; default virtual behavior unchanged.
- Existing models deserialize with materialized=false and same canonical JSON.
- Risk: full recompute on large tables is slower; acceptable for follow-up.
- Rollback: revert materialized flag/capability/storage changes and tests/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/web-runtime test`, `pnpm --dir apps/website test`
- OpenSpec strict validation / change-size / sdd-state checks after verify.md
