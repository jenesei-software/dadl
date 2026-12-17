# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-data/**, docs/data-engine.md

Planning fingerprint: `sha256:89ad58794863c014d5bcc1c1807fcc1bc821ac440cef451ff5528877335bbd16`

Implementation fingerprint: `sha256:1b2592c2ceef81b65111545fed0f1de4ef2ebeb268acede37f68a05dd5e85206`

## Acceptance criteria

- [x] `cargo metadata` lists `dadl-data` and `cargo test -p dadl-data` passes - evidence: `cargo metadata --no-deps` reported packages `dadl-model,dadl-parser,dadl-analyzer,dadl-data,dadl-cli`; `cargo test -p dadl-data` passed (2 unit + 17 integration tests); full workspace passed 49 tests.
- [x] `dadl-data` exposes provider-neutral `StoragePort`, capability descriptor, logical DTOs, stable `DataError` taxonomy with no SQL/PostgreSQL dependency - evidence: `crates/dadl-data/src/{port,capabilities,error,record,query,schema}.rs`; `cargo tree -p dadl-data` showed only `async-trait`, `dadl-model`, `serde_json`, `sha2`, `uuid`, dev `pollster`; `provider_hits: 0` for postgres/sqlx/diesel/tokio-postgres.
- [x] `InMemoryStorage` implements `StoragePort` and reports matching capabilities - evidence: `impl StoragePort for InMemoryStorage` in `memory.rs`; tests `memory_adapter_implements_logical_port` and `capabilities_describe_logical_support` passed; descriptor advertises transactions, Serializable isolation, transactional DDL, JSON extension, all filter operators, sort, pagination, optimistic concurrency, Additive+Destructive classes (not Backfill).
- [x] Transactions isolate writes until commit, rollback restores committed state, failed operation prevents partial commit - evidence: snapshot transaction implementation in `memory.rs`; tests `failed_operation_rolls_back_transaction` and `mutations_require_an_active_transaction` passed.
- [x] Optimistic concurrency rejects stale versions with `ConcurrencyConflict` and leaves record unchanged - evidence: test `stale_version_conflicts_without_overwriting` passed for both update and delete; test `update_increments_version_and_extra_roundtrips` verified version increments and extra preserves.
- [x] Insert/update/delete enforce constraints and stable errors - evidence: tests `defaults_and_required_type_enum_checks`, `unique_foreign_key_and_delete_restrict`, and `unknown_entity_and_field_errors` passed with `NotNull`, `Check`, `Unique`, `ForeignKey`, `NotFound`, `SchemaConflict` assertions.
- [x] Typed queries reject invalid queries with `InvalidQuery` and return deterministic pages with metadata - evidence: tests `valid_query_returns_deterministic_page` (filters, sort with `_id` tie-breaker, limit/offset, total) and `invalid_query_is_rejected` (unknown field/entity, bad literal, bad limit, bad sort) passed.
- [x] Schema state/plan application implements additive, destructive opt-in, backfill rejection, history, and activation rules - evidence: tests `initial_and_additive_schema_plan_activates_version`, `destructive_plan_blocked_without_opt_in` (blocked records Failed + keeps v1; opt-in applies and removes field), `backfill_plan_unsupported` (`UnsupportedCapability`), `schema_apply_fails_while_transaction_is_open` (`SchemaConflict`), and schema unit tests `plan_hash_is_deterministic`/`initial_plan_creates_all_entities_as_additive` passed.
- [x] Computed-field boundary remains intact - evidence: `crates/dadl-data` has no computed-field storage or materialization path; `InMemoryStorage` only creates/updates fields declared in the Application Model (`validate_record_fields`, `apply_plan_inner`), matching `docs/data-engine.md` §8; no computed column code exists.
- [x] `docs/data-engine.md` notes implemented `dadl-data` port crate and in-memory adapter status - evidence: `docs/data-engine.md` §9 updated with implementation status mentioning `crates/dadl-data`, `StoragePort`, `InMemoryStorage`, and remaining `implement-postgres-data-adapter` follow-up; verification script returned `crate:true, port:true, memory:true, postgresFollowup:true`.
- [x] Existing workspace tests and SDD checks remain green - evidence: `cargo fmt --all -- --check` (exit 0), `cargo clippy --workspace --all-targets -- -D warnings` (exit 0), `cargo test --workspace` (all suites passed), `openspec validate --all --strict` passed, `check-change-size.mjs` passed, `sdd-state.mjs check` passed after this verification.

## OpenSpec scenarios

### dadl-data-port-api

- [x] Provider-neutral crate and port trait / Memory adapter implements the logical port - evidence: test `memory_adapter_implements_logical_port` compiles and runs generic `async fn smoke<P: StoragePort>` with `InMemoryStorage`, applying schema, inserting in a transaction, committing, and querying.
- [x] Provider-neutral crate and port trait / No provider dependency in the port crate - evidence: `cargo tree -p dadl-data` output contains no PostgreSQL/SQL driver (`provider_hits: 0`); public crate API uses only logical DTOs/UUID/JSON/model types.
- [x] Adapter capability descriptor / Capabilities describe logical support - evidence: test `capabilities_describe_logical_support` asserts transactions, transactional DDL, JSON extension, sort, pagination, optimistic concurrency, filter operators, and schema classes; `StorageCapabilities` fields expose all required descriptors.
- [x] Stable logical error taxonomy / Error categories carry logical detail - evidence: tests assert `DataError::AdapterFailure`, `ConstraintViolation{NotNull|Check|Unique|ForeignKey}`, `ConcurrencyConflict`, `InvalidQuery`, `UnsupportedCapability`, `SchemaConflict`, `MigrationRequired`, and `NotFound` variants; Display implementation in `error.rs` covers all eight categories.
- [x] Record, value, query, and schema-plan DTOs / Logical DTOs model all MVP values and schema metadata - evidence: test `logical_dtos_model_all_mvp_values_and_schema_metadata` constructs all eight `DataValue` variants, typed `Query` filter/sort/page, `SchemaChange` classes, `MigrationStatus`, and `ApplyOptions`; `lib.rs` re-exports these DTOs.
- [x] Record, value, query, and schema-plan DTOs / Schema plan carries classification and deterministic hash - evidence: unit tests `plan_hash_is_deterministic` (64-char equal hashes for identical plans) and `initial_plan_creates_all_entities_as_additive`; integration test asserts `plan_hash.len() == 64` and preserved Backfill/Destructive changes.

### dadl-data-memory-adapter

- [x] Transactional unit of work / Failed operation rolls back transaction - evidence: test `failed_operation_rolls_back_transaction` inserts valid role, fails required-name insert with `NotNull`, rolls back, and queries total 0.
- [x] Transactional unit of work / Mutations require an active transaction - evidence: test `mutations_require_an_active_transaction` asserts `AdapterFailure` when inserting without `begin_transaction`.
- [x] Optimistic concurrency and record CRUD / Stale version conflicts without overwriting - evidence: test `stale_version_conflicts_without_overwriting` asserts `ConcurrencyConflict` for stale update and delete and verifies stored record remains at version 2 with `Owner`.
- [x] Optimistic concurrency and record CRUD / Update increments version and extra round-trips - evidence: test `update_increments_version_and_extra_roundtrips` asserts version 1->2, updated title, extra JSON round-trip, and default priority `Integer(1)`.
- [x] Data validation against the active model / Defaults and required, type, and enum checks - evidence: test `defaults_and_required_type_enum_checks` asserts status default `active`, optional role null, missing name `NotNull`, wrong priority type `Check`, undeclared enum `Check`.
- [x] Data validation against the active model / Unique, foreign key, and delete restrict - evidence: test `unique_foreign_key_and_delete_restrict` asserts duplicate email `Unique`, missing role target `ForeignKey`, referenced role delete `ForeignKey`, and record remains.
- [x] Data validation against the active model / Unknown entity and field errors - evidence: test `unknown_entity_and_field_errors` asserts `NotFound { id: None }` for unknown entity and `SchemaConflict` for unknown field.
- [x] Query validation, filtering, sorting, and pagination / Valid query returns deterministic page - evidence: test `valid_query_returns_deterministic_page` asserts And/Compare/In/IsNull filter, sort by priority/title with `_id` tie-breaker, total 3, limit/offset echo, first page `["a","c"]`, second page `["b"]`.
- [x] Query validation, filtering, sorting, and pagination / Invalid query is rejected - evidence: test `invalid_query_is_rejected` asserts `InvalidQuery` for unknown field/entity, literal type mismatch, limit 0, limit > MAX, and unknown sort field.
- [x] Schema state and safe plan application / Initial and additive schema plan activates version - evidence: test `initial_and_additive_schema_plan_activates_version` asserts initial migration Applied with 64-char hash, adds `severity` field default `normal` to existing row, version 1->2 active, history length 2.
- [x] Schema state and safe plan application / Destructive plan blocked without opt-in - evidence: test `destructive_plan_blocked_without_opt_in` asserts `MigrationRequired`, Failed migration record, active version stays 1, priority value preserved.
- [x] Schema state and safe plan application / Destructive plan applies with explicit opt-in - evidence: same test applies plan with `allow_destructive: true`, asserts Applied migration, active version 2, `priority` field removed.
- [x] Schema state and safe plan application / Backfill plan unsupported - evidence: test `backfill_plan_unsupported` asserts `UnsupportedCapability` for Backfill class, active version stays 1, Failed migration recorded.
- [x] Capability enforcement / Nested transaction is rejected - evidence: test `nested_transaction_is_rejected` asserts `UnsupportedCapability` on second begin, keeps active transaction usable, commits and queries total 1; separate test asserts `SchemaConflict` when schema apply while transaction open.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace`: passed (49 tests total: analyzer 11, CLI 9, data unit 2, data conformance 17, model 2, parser 8)
- `cargo metadata --no-deps`: lists `dadl-model,dadl-parser,dadl-analyzer,dadl-data,dadl-cli`
- `cargo tree -p dadl-data`: only `async-trait`, `dadl-model`, `serde_json`, `sha2`, `uuid`, dev `pollster`; no postgres/sqlx/diesel dependency
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget (4 capabilities, 24 scenarios)`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed (`Schema 'sdd-loop' is valid`)
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed (`8 passed, 0 failed`)
- Documentation status check: `docs/data-engine.md` mentions `crates/dadl-data`, `StoragePort`, `InMemoryStorage`, and `implement-postgres-data-adapter`
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None.

## Residual gaps

- None for this change. PostgreSQL adapter, schema planner diff/backfill transformations, explicit rename-stable IDs, Expression/Dependency engines, and permissions remain follow-up changes per `docs/data-engine.md` §9 and `clarify.md`.
