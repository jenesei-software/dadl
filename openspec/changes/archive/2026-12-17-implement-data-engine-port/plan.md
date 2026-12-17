# Plan

## Approach

Add a new workspace library crate `crates/dadl-data` implementing the logical storage
port and an in-memory conformance adapter, without any database/provider dependency.
The crate is organized into focused modules:

1. `error.rs` — `DataError` stable taxonomy and `ConstraintKind`.
2. `capabilities.rs` — `StorageCapabilities`, `IsolationLevel`, `FilterOperator`, and
   `ChangeClass` support descriptor.
3. `record.rs` — `DataValue`, `RecordId` (UUID alias), `Record`, `NewRecord`,
   `RecordPatch`.
4. `query.rs` — `ComparisonOperator`, `Filter`, `FilterOperator`, `Sort`,
   `SortDirection`, `PageRequest`, `Query`, `Page`.
5. `schema.rs` — `SchemaState`, `SchemaPlan`, `SchemaChange`, `SchemaChangeKind`,
   `ChangeClass`, `ApplyOptions`, `MigrationRecord`, `MigrationStatus`, and
   deterministic SHA-256 plan hash.
6. `port.rs` — `#[async_trait] StoragePort` trait.
7. `memory.rs` — `InMemoryStorage` implementing `StoragePort` with snapshot
   transactions, validation, optimistic concurrency, typed queries, and schema-plan
   application.

Add integration tests in `crates/dadl-data/tests/port_conformance.rs` that exercise
every scenario from both capability specs. Update `docs/data-engine.md` with an
implementation-status note describing what the crate implements and what remains for
the PostgreSQL adapter.

## Affected files and modules

- `Cargo.toml`: add `crates/dadl-data` workspace member and workspace dependencies
  (`async-trait`, `sha2`, `uuid`, `pollster` dev).
- `crates/dadl-data/Cargo.toml`: crate manifest.
- `crates/dadl-data/src/{lib,error,capabilities,record,query,schema,port,memory}.rs`.
- `crates/dadl-data/tests/port_conformance.rs`: conformance and regression tests.
- `docs/data-engine.md`: implementation status for `dadl-data` and in-memory adapter.

## Documentation impact

- `docs/data-engine.md`: add implementation-status subsection (or update §9 follow-ups)
  noting `crates/dadl-data` implements logical port DTOs, `StoragePort`, and
  `InMemoryStorage`, and that PostgreSQL adapter/planner/backfills remain follow-ups.
- No changes to `README.md`, `AGENTS.md`, `.agents/rules/`, or `docs/language.md`.

## Decisions and alternatives

- **`async-trait` port with adapter-managed single active transaction** -> keeps the
  logical contract async/runtime-neutral without committing to tokio/SQLx; avoids
  `Box<dyn Transaction>` lifetime complexity. Alternative: sync trait or separate
  transaction trait object, rejected as either blocking or over-engineered for the
  in-memory conformance scope.
- **Typed `DataValue` enum** -> enforces logical value kinds and provider neutrality;
  `extra` stays opaque `serde_json::Value`. Alternative: `serde_json::Value`
  everywhere, rejected because it loses typed decimal/date/reference semantics.
- **Snapshot transactions in memory** -> `begin_transaction` clones committed state,
  mutations apply to the snapshot, `commit_transaction` swaps it, rollback drops it;
  mutations require an active transaction and schema apply fails while a transaction is
  open.
- **Deterministic plan hash** -> canonical JSON of plan content hashed with SHA-256;
  no provider dependency.
- **In-memory schema classes** -> supports `Additive` and `Destructive` (opt-in) to
  test apply/activation/history; `Backfill` is explicitly rejected with
  `UnsupportedCapability`.
- **Query validation** -> rejects unknown entity/field, unsupported operator, and page
  limits outside `1..=1000`; filtering/sorting always append `_id` tie-breaker for
  determinism.

## Compatibility, risks, and rollback

- **Risk: semantics drift between specs and memory adapter** -> tests mirror each
  scenario name from both specs and assert concrete errors/results.
- **Risk: incomplete schema apply leaves partial state** -> apply works on a cloned
  state and only commits on success; failed migrations are recorded in history while
  tables/active model remain unchanged.
- **Risk: transaction leaks partial writes** -> all mutations target snapshot state;
  failed operations never mutate committed state; rollback drops snapshot.
- **Risk: provider leakage** -> `dadl-data` has no SQL/driver dependency; `cargo tree`
  check in verification.
- **Rollback:** remove the new crate, workspace member/dependencies, tests, and doc
  status note; existing crates/CLI are untouched.

## Open assumptions

- `clarify.md` records the async trait shape, single-active-transaction model, schema
  plan DTO, dependency set, and deferred planner/PostgreSQL/stable-ID work.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` (includes new `dadl-data` conformance tests)
- `cargo metadata --no-deps` lists `dadl-data`
- `cargo tree -p dadl-data` shows no PostgreSQL/SQL driver dependency
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
