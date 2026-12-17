# Tasks

## 1. Implementation

- [x] 1.1 Add `crates/dadl-data` to the workspace and define its manifest with `async-trait`, `dadl-model`, `serde_json`, `sha2`, `uuid`, and dev-dependency `pollster`; verification: `cargo metadata --no-deps` lists `dadl-data`.
- [x] 1.2 Implement `error.rs`, `capabilities.rs`, and `record.rs` with `DataError`, `ConstraintKind`, `StorageCapabilities`, `IsolationLevel`, `FilterOperator`, `ChangeClass`, `DataValue`, `Record`, `NewRecord`, and `RecordPatch`; verification: crate compiles and DTO tests cover value variants and error categories.
- [x] 1.3 Implement `query.rs`, `schema.rs`, and `port.rs` with query DTOs, schema state/plan/change/migration DTOs, deterministic plan hash, and the async `StoragePort` trait; verification: unit tests cover plan hash determinism and all DTO constructions.
- [x] 1.4 Implement `InMemoryStorage` transactions, CRUD, validation/defaults/constraints (required/type/enum/unique/FK/delete restrict), unknown entity/field errors, opaque `extra`, and optimistic concurrency; verification: conformance tests for transaction rollback, outside-transaction failure, stale version conflict, update version increment, defaults/constraints, and unknown entity/field.
- [x] 1.5 Implement `InMemoryStorage` typed query validation, filter evaluation, deterministic sorting with `_id` tie-breaker, and limit/offset pagination with `Page` metadata; verification: tests cover valid filter/sort/page results and `InvalidQuery` rejections for unknown field/operator/limit.
- [x] 1.6 Implement `InMemoryStorage` schema state and `apply_schema_plan` for additive and destructive-opt-in plans, migration history recording, active version activation, transaction-open rejection, and backfill rejection; verification: tests cover initial/additive apply, destructive blocked/opt-in, failed history, and `UnsupportedCapability` for backfill and nested transactions.
- [x] 1.7 Add integration tests in `crates/dadl-data/tests/port_conformance.rs` covering every scenario in both delta specs plus provider-neutral generic port usage; verification: `cargo test -p dadl-data` passes.

## 2. Documentation

- [x] 2.1 Update `docs/data-engine.md` with the `dadl-data` implementation status (logical port crate and in-memory adapter implemented; PG adapter/planner/backfills remain follow-ups); verification: document names `crates/dadl-data`, `StoragePort`, and `InMemoryStorage` consistently with the code.

## 3. Verification

- [x] 3.1 Run code quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; verification: all commands exit `0`.
- [x] 3.2 Verify crate scope and provider neutrality: `cargo metadata --no-deps` lists `dadl-data`; `cargo tree -p dadl-data` has no PostgreSQL/SQL driver dependency; verification: both commands show expected output.
- [x] 3.3 Run SDD checks: `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
