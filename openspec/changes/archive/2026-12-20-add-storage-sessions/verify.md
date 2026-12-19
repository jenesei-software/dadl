# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data/src/port.rs, crates/dadl-data-postgres/src/storage.rs, crates/dadl-runtime/src/runtime.rs, crates/dadl-runtime/src/api.rs, docs/runtime.md, docs/data-engine.md, docs/roadmap.md

Planning fingerprint: `sha256:e0e6e8b831fffb145a9821b227f53c5cb02fa293cf27ff93b63891473a1a811c`

Implementation fingerprint: `sha256:1443e556d87650a8c8f7fffa838c7d9994e48288356db012ab24d62b3bc3aa27`

## Acceptance criteria

- [x] `StoragePort` optional `open_session` default and Postgres independent session implementation - evidence: trait default `None`; `PostgresStorage::open_session` clones pool/options/app/schema/model with no transaction; existing adapters compile unchanged.
- [x] Runtime uses `StorageLease` sessions without holding global mutex during requests, with exclusive fallback for non-session adapters - evidence: `StorageLease` + `Runtime::storage_lease`; all CRUD/history/query/schema_state handlers use lease; runtime unit tests `session_adapter_leases_are_independent` and `non_session_adapter_uses_exclusive_lease` pass.
- [x] Existing CRUD/transaction/rollback/PostgreSQL integration behavior preserved - evidence: full workspace test suite with PostgreSQL passed (runtime_api, postgres_runtime, security, etc.).
- [x] Docs/roadmap updated; fmt/clippy/tests/website build/OpenSpec checks pass - evidence: checks below.

## OpenSpec scenarios

### dadl-data-port-api

- [x] Optional storage session factory / Generic StoragePort implementation remains compatible - evidence: InMemory uses default None, all existing tests pass; runtime fallback test asserts Exclusive.
- [x] Optional storage session factory / Pooled adapter provides independent sessions - evidence: Postgres implementation returns session; compiled/checked and full Postgres runtime tests pass.

### dadl-runtime-api

- [x] Concurrent request storage sessions / Concurrent requests run without global mutex serialization - evidence: runtime `session_adapter_leases_are_independent` acquires two leases concurrently without dropping first and asserts both Session.
- [x] Concurrent request storage sessions / Non-session adapter keeps exclusive transaction safety - evidence: `non_session_adapter_uses_exclusive_lease` + all InMemory API/transaction tests pass.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (runtime lib 7 tests, runtime API/Postgres/security suites)
- `pnpm --dir apps/website test`: 13 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-storage-sessions --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. InMemoryStorage remains serialized by the runtime mutex because its state is single-process mutable storage; PostgreSQL requests now run in independent per-request sessions limited by pool capacity.

## Residual gaps

- Further D backlog items (computed materialization, query indexing/pushdown, TLS verify-full test env, migration CLI/UI, stable-identity docs) remain; storage session concurrency is implemented.
