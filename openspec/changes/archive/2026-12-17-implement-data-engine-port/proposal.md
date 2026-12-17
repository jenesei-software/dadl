## Goal

Implement the provider-neutral logical Data Engine storage port and an in-memory
conformance adapter as the new Rust crate `dadl-data`. The crate defines the logical
DTOs, error taxonomy, query/schema-plan types, and async `StoragePort` contract from
`docs/data-engine.md`, plus an in-memory adapter that proves the contract end to end
without any PostgreSQL or SQL dependency.

## Context

The archived `design-data-engine-storage-port` change defines the normative storage
port contract, hybrid mapping, migrations, JSONB policy, and computed-field policy in
`docs/data-engine.md`. It intentionally left Rust trait signatures, async/runtime
primitives, and the in-memory conformance adapter to this follow-up change.

No storage crate exists yet. The current workspace contains `dadl-model`,
`dadl-parser`, `dadl-analyzer`, and `dadl-cli`. This change adds `dadl-data` as a
library crate with a runtime-neutral async port (via `async-trait`) and an in-memory
adapter usable by tests and future `dadl-data-postgres` conformance tests.

## In scope / out of scope

### In scope

- New workspace crate `crates/dadl-data` with provider-neutral logical API:
  - `StoragePort` async trait and `StorageCapabilities`;
  - stable `DataError` taxonomy and constraint violation kinds;
  - typed `DataValue`, `Record`, `NewRecord`, `RecordPatch`;
  - typed `Query`, filters, sort, pagination, and `Page`;
  - `SchemaState`, `SchemaPlan`, `SchemaChange`, `ChangeClass`, `ApplyOptions`,
    `MigrationRecord`.
- In-memory `InMemoryStorage` adapter implementing `StoragePort`:
  - capability descriptor with supported isolation/operators/schema classes;
  - atomic unit-of-work transactions with commit/rollback and rollback on failure;
  - CRUD against active Application Model with defaults, required, type checks,
    unique, enum check, reference foreign-key validation, and delete restrict;
  - optimistic concurrency via `_version`;
  - typed query validation, filtering, deterministic sorting, and pagination;
  - schema state and additive/destructive-opt-in schema plan application with
    migration history recording and active-version activation only on success;
  - explicit rejection of unsupported capabilities with `UnsupportedCapability`.
- Unit/integration conformance tests for the logical port and memory adapter.
- Documentation update in `docs/data-engine.md` noting the implemented port crate and
  in-memory adapter boundary.

### Out of scope

- PostgreSQL adapter, SQL generation, SQLx/tokio/driver selection, or running a
  database.
- Schema planner diff engine and backfill transformations (types and additive/destructive
  apply exist; planning/backfills are follow-up).
- Explicit rename-stable identifiers in the language.
- Expression Engine, Dependency Engine, computed-field evaluation/materialization.
- Permissions, authentication, workflows, HTTP API, UI Runtime.
- JSONB `_extra` querying/indexing (only stored as opaque JSON value with the policy
  boundary documented).

## Acceptance criteria

- [ ] `cargo metadata` lists the new `dadl-data` workspace crate and `cargo test -p dadl-data` passes.
- [ ] `dadl-data` exposes the provider-neutral `StoragePort` trait, capability descriptor, logical DTOs, and stable `DataError` taxonomy, with no SQL/PostgreSQL-specific dependency in the crate.
- [ ] `InMemoryStorage` implements `StoragePort` and reports capabilities matching its behavior.
- [ ] Transactions isolate writes until commit, rollback restores previous committed state, and a failed operation prevents partial commit.
- [ ] Optimistic concurrency rejects stale expected versions with `ConcurrencyConflict` and leaves the record unchanged.
- [ ] Insert/update/delete enforce required, type, enum, unique, and reference constraints with stable `ConstraintViolation` kinds and stable errors for unknown entities/fields.
- [ ] Typed queries reject unknown fields, unsupported operators, and invalid pagination with `InvalidQuery`; valid filters/sort/pagination return deterministic pages with total metadata.
- [ ] Schema state and plan application create initial tables, apply additive changes, reject backfill as `UnsupportedCapability`, require explicit opt-in for destructive changes (`MigrationRequired`), record migration success/failure, and activate the target model version only after success.
- [ ] Computed-field boundary remains intact: no computed storage columns are created, and no implicit materialization path exists in the port crate.
- [ ] `docs/data-engine.md` notes the implemented `dadl-data` port crate and in-memory adapter status.
- [ ] Existing workspace tests and SDD checks remain green.

## Capabilities

### New Capabilities

- `dadl-data-port-api`: Logical Rust API of `dadl-data` — provider-neutral port trait, DTOs, capabilities, errors, query types, and schema-plan types.
- `dadl-data-memory-adapter`: In-memory conformance adapter behavior for transactions, CRUD constraints, optimistic concurrency, queries, schema application, and capability enforcement.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- `async-trait` + logical async methods are acceptable for the provider-neutral port; concrete runtime/driver choice remains with the future PostgreSQL adapter.
- In-memory adapter supports `additive` and `destructive` (with opt-in) schema classes; `backfill` is explicitly unsupported.
- In-memory adapter stores `_extra` as opaque JSON without typed query support, matching the v1 JSONB policy.
- Existing workspace crates and CLI behavior are not changed by this change.
