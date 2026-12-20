# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data/src/{expression,lib,memory}.rs, crates/dadl-data/tests/materialized_fields.rs, crates/dadl-data-postgres/src/{storage,sql,sql_expr}.rs, crates/dadl-data-postgres/tests/postgres_conformance.rs, docs/{data-engine,roadmap}.md

Planning fingerprint: `sha256:9e6b99df9150be2efa2b23790feac70bc842300dbba6d5ded6b517e64a2500f3`

Implementation fingerprint: `sha256:3ac161707c5a2c02c11850a5f86f485e557f58778601537855135ed6bd237f6f`

## Acceptance criteria

- [x] Incremental reverse-reference invalidation recomputes only affected records including nested reference chains; unrelated rows untouched - evidence: memory test `nested_reference_chain_invalidates_downstream_materialized_fields`; PostgreSQL test sets unrelated row columns to `STALE`, updates linked task/user, asserts STALE remains and linked row fresh.
- [x] Migrations still reflect backfill semantics and existing rollback tests pass - evidence: full `apply_plan_inner` still uses `evaluate_materialized_fields`; workspace tests pass.
- [x] PostgreSQL query pushdown reads stored materialized columns for filter/sort/expression paths - evidence: `postgres_materialized_computed_fields_recompute_and_backfill` queries filter on `label` and sort on `owner_name`/`label` after updates; sql.rs/sql_expr.rs column branches.

## OpenSpec scenarios

### dadl-computed-field-storage

- [x] Incremental materialized invalidation and pushdown / Unrelated records are not rewritten - evidence: PostgreSQL sentinel assertions + nested memory chain test.
- [x] Incremental materialized invalidation and pushdown / Materialized field query pushdown - evidence: PostgreSQL filter/sort materialized query assertions passed.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test`: 10 passed; build passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate optimize-materialized-computed-fields --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after archive

## Specification deviations

- PostgreSQL targeted evaluation still loads a table snapshot to resolve expressions before updating only affected rows; avoiding snapshot reads is documented as a future performance follow-up.

## Residual gaps

- Avoiding full table snapshot reads during PostgreSQL targeted recomputation remains optional performance work.
