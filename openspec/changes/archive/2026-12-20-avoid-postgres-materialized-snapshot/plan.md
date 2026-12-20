# Plan

## Approach

1. Implement targeted PostgreSQL loader and switch targeted refresh to it.
2. Add nested-chain Postgres conformance test; update docs/roadmap.

## Affected files

- `crates/dadl-data-postgres/src/storage.rs`
- `crates/dadl-data-postgres/tests/postgres_conformance.rs`
- `docs/data-engine.md`, `docs/roadmap.md`

## Documentation impact

- `docs/data-engine.md`: document targeted PostgreSQL input loading/no full snapshot
  for write invalidation (migrations still full backfill).
- `docs/roadmap.md`: mark D-02 optional performance follow-up complete.

## Decisions and alternatives

- Query reverse edges in SQL instead of loading child tables; fetch referenced forward
  target rows by id batches recursively so computed expression paths remain available.
- Reuse existing `evaluate_materialized_fields_for_records` evaluation/invalidation
  semantics to preserve behavior.

## Compatibility, risks, rollback

- Behavior-preserving internal optimization; full table load remains for migrations.
- Risk: reference target missing/null handled; FK ensures loaded targets; queries use
  existing physical columns/indexes.
- Rollback: revert targeted loader call and helper/test/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env (materialized tests)
- frontend tests/build/parity, OpenSpec/SDD checks
