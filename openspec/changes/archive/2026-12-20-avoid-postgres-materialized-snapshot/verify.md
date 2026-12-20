# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data-postgres/src/storage.rs, crates/dadl-data-postgres/tests/postgres_conformance.rs, docs/{data-engine.md,roadmap.md}

Planning fingerprint: `sha256:3d37cfeca1d9205a073729c4fa9d8f5664f56c0487a44131ccb6240c89065054`

Implementation fingerprint: `sha256:c651771e9f8c4fa586fbbbe6d8caa0a92cb1c3c9fcfdf3736978fa66523d5769`

## Acceptance criteria

- [x] PostgreSQL targeted materialized input loader queries reverse edges for affected records and loads only affected + transitively referenced targets by id batches; targeted refresh uses it while migration backfill keeps full load - evidence: `refresh_materialized_fields_for` calls `load_materialized_inputs_for`; no `load_all_tables` call remains in targeted refresh, only `refresh_materialized_fields` migration path.
- [x] Existing materialized recompute/backfill behavior preserved - evidence: `postgres_materialized_computed_fields_recompute_and_backfill` passes (stored columns, owner change refresh, stale unrelated sentinel preserved, query pushdown, destructive disable).
- [x] Nested reference chain (intermediate entity without materialized fields) and unrelated-row safety verified on PostgreSQL - evidence: `postgres_materialized_nested_chain_targeted_refresh` passed with team -> user -> task chain and stale unrelated task preserved.
- [x] Docs updated (`docs/data-engine.md`, `docs/roadmap.md`) - evidence: snapshot-read limitation replaced by targeted loading description; D-02 marked complete.

## OpenSpec scenarios

### dadl-computed-field-storage

- [x] Targeted PostgreSQL materialized evaluation inputs / Nested chain targeted refresh without full snapshots - evidence: nested-chain PostgreSQL conformance test passing plus implementation uses reverse-edge SQL and batched id fetches rather than full table snapshots.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/studio test` / `build`: 6 passed / passed
- `pnpm --dir apps/web-runtime test` / `build`: 10 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed; `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- Reverse-edge discovery queries one affected record/edge at a time and forward target fetch batches ids per entity; very large fan-out batching optimization remains possible.

## Residual gaps

None required for D-02 remaining scope.
