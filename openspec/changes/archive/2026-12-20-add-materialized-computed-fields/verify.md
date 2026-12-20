# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-model/src/lib.rs, crates/dadl-analyzer/src/lib.rs, crates/dadl-data/src/{capabilities,expression,memory,schema_planner}.rs, crates/dadl-data-postgres/src/{ddl,sql,storage}.rs, crates/dadl-runtime/src/{json,api}.rs, tests under dadl-model/dadl-analyzer/dadl-data/dadl-data-postgres/dadl-runtime, docs/{data-engine,language,roadmap}.md

Planning fingerprint: `sha256:3db0f53f7fa4dbf165c2f31e5410a1f35b70578344f7cee4c02714cc9362864f`

Implementation fingerprint: `sha256:56fc173b2a22a713ca83f9cc2fad80f555f6e8d2a28ca6bb4afe493dd6f49e04`

## Acceptance criteria

- [x] `materialized: true` declaration accepted only on computed fields, non-computed materialized rejected, virtual canonical JSON unchanged - evidence: analyzer test `validates_computed_fields_and_chains`/`rejects_invalid_computed_field_declarations`; model test `materialized_flag_serializes_only_when_true`.
- [x] Materialized fields are physical columns in planner/memory/PostgreSQL with enable backfill, destructive disable, type change, recomputation and rollback - evidence: `materialized_fields.rs` tests, `postgres_materialized_computed_fields_recompute_and_backfill`, `SchemaPlanner` physical field changes.
- [x] Cross-record reference invalidation keeps dependents fresh in same transaction and failure rolls back - evidence: memory test updates user name -> task owner_name/label; Postgres test updates user -> task; division-by-zero memory test rolls back version/value.
- [x] Client writes rejected; API `fields` omits materialized computed columns and exposes `computed` - evidence: runtime test `materialized_computed_fields_stay_out_of_api_fields_and_refresh`.
- [x] Capability flag rejects unsupported adapters - evidence: `unsupported_adapter_capability_is_rejected`; both adapters call `require_materialized_computed_fields`.

## OpenSpec scenarios

### dadl-computed-field-storage

- [x] Materialized computed-field declaration / Declaration validation and canonical compatibility - evidence: analyzer/model tests.
- [x] Materialized computed-field declaration / Client writes remain rejected - evidence: memory/Postgres/runtime write-computed tests.
- [x] Physical materialized columns and recomputation / Physical storage and same/cross-record invalidation - evidence: memory + Postgres materialized tests.
- [x] Physical materialized columns and recomputation / Migration enable/disable and rollback - evidence: virtual->materialized backfill tests; remove materialization destructive tests; rollback test.
- [x] Materialized capability enforcement / Unsupported adapter rejected - evidence: `unsupported_adapter_capability_is_rejected`.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (including new memory, runtime, PostgreSQL tests)
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-materialized-computed-fields --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- Invalidation currently recomputes all materialized fields across active-model tables inside the transaction rather than incrementally following reverse reference edges; correctness matches the contract and incremental optimization is documented as a performance follow-up.

## Residual gaps

- Incremental dependency-driven invalidation and reading stored columns in query pushdown remain optional performance follow-ups.
