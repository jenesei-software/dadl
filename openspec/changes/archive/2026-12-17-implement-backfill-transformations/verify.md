# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data/**, crates/dadl-data-postgres/**, docs/data-engine.md

Planning fingerprint: `sha256:47bb6a5d0a169fc2873ca15073f328532fbead666cf16ff2cbeb2b8bb5907e64`

Implementation fingerprint: `sha256:ec321e12722c2104ee84e7ecc572b3b036092c65e90743df72e53bbf654a7981`

## Acceptance criteria

- [x] `SchemaChange` carries optional `BackfillTransformation` included in deterministic plan hash; `SchemaPlanner::plan_with_backfills` attaches transformations and fill values - evidence: planner test `planner_attaches_backfill_transformations_and_fill_values` asserts distinct hashes with/without fill, `FillWith("C1")` vs `FillNulls`, and Convert/FillNulls/Validate/RebuildConstraint for price/due/note/name/status/owner.
- [x] Both adapters advertise `Backfill` in `schema_change_classes` - evidence: memory capability test and PostgreSQL capability test assert `.contains(&ChangeClass::Backfill)`.
- [x] Memory adapter applies all backfill transformation categories with stable errors and atomic failure - evidence: test `memory_applies_all_backfill_transformations` verifies code fill, price Integer->Decimal, due Date->Datetime, note default fill, unique/enum/FK validation success; `memory_backfill_validation_failures_are_atomic` verifies `Unique`, `Check`, `ForeignKey` failures keep active version 1; updated port/planner tests verify FillNulls `NotNull` failure and `FillWith` success with failed migration history.
- [x] PostgreSQL adapter executes all backfill transformation categories transactionally with history/rollback - evidence: test `postgres_backfill_transformations` verifies code FillWith + NOT NULL, price numeric cast, due timestamptz cast, note default null fill + NOT NULL, unique constraint on name, enum check including `archived`, FK owner retargeted to team, persisted values; failed AddField FillNulls -> `NotNull`, failed enum tightening -> `Check`, both roll back column/data changes and keep active version 2 with failed migration record.
- [x] Existing tests expecting UnsupportedCapability for Backfill updated; new memory/PG success and failure tests added - evidence: `backfill_plan_executes_and_requires_fill_value`, `memory_destructive_type_alter_requires_opt_in_and_backfill_rejected`, PG adapter conformance backfill segment updated; new `crates/dadl-data/tests/backfills.rs` (3 tests) and `postgres_backfill_transformations`.
- [x] Existing workspace tests remain green; fmt/clippy/SDD checks pass - evidence: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with PostgreSQL env (107 tests passed), `openspec validate --all --strict`, `check-change-size`, `sdd-state` all passed.
- [x] `docs/data-engine.md` reflects implemented backfill transformations and remaining follow-ups - evidence: §7.1/§7.3 document `BackfillTransformation`, `plan_with_backfills`, adapter execution/rollback semantics; §9.3 updated status.

## OpenSpec scenarios

### dadl-backfill-transformations

- [x] Transformation metadata and planner API / Planner attaches explicit transformations - evidence: `planner_attaches_backfill_transformations_and_fill_values` asserts AddField FillWith/FillNulls, Convert, FillNulls, Validate, RebuildConstraint on planned changes.
- [x] Transformation metadata and planner API / Plan hash includes transformations - evidence: same test asserts `plan_without_fill.plan_hash != plan.plan_hash` and transformation fields present.
- [x] Memory backfill execution / Memory conversion and fill successes - evidence: `memory_applies_all_backfill_transformations` verifies transformed values/defaults and active version 2.
- [x] Memory backfill execution / Memory backfill validation failure is atomic - evidence: `memory_backfill_validation_failures_are_atomic` asserts `Unique`/`Check`/`ForeignKey` errors and active version remains 1; port test asserts `NotNull` failure with failed migration and state unchanged.
- [x] PostgreSQL backfill execution / PostgreSQL backfill transformations apply - evidence: `postgres_backfill_transformations` verifies column types/nullability, unique/FK/check constraints, persisted values, applied history and active version 2.
- [x] PostgreSQL backfill execution / PostgreSQL backfill failure rolls back - evidence: same test verifies missing required fill and enum tightening fail with NotNull/Check, rollback schema/data, record failed migration, active version remains 2.

### dadl-data-memory-adapter

- [x] Schema state and safe plan application / Initial and additive schema plan activates version - evidence: existing memory tests pass.
- [x] Schema state and safe plan application / Destructive plan blocked without opt-in - evidence: existing `destructive_plan_blocked_without_opt_in` passes.
- [x] Schema state and safe plan application / Destructive plan applies with explicit opt-in - evidence: existing destructive opt-in tests pass.
- [x] Schema state and safe plan application / Backfill plan unsupported - evidence: updated test applies FillWith backfill successfully, records applied migration, activates version 2 (and FillNulls failure returns NotNull with failed history).
- [x] Capability enforcement / Nested transaction is rejected - evidence: existing `nested_transaction_is_rejected` passes; capabilities include Backfill.

### dadl-data-postgres-adapter

- [x] PostgreSQL connection and capabilities / Connect and capability report - evidence: `postgres_adapter_conformance` asserts capabilities contain Additive, Backfill, Destructive classes.

### dadl-data-postgres-schema

- [x] Safe schema-plan application and metadata / Initial and additive plans apply and activate - evidence: existing PG planner/adapter tests pass.
- [x] Safe schema-plan application and metadata / Destructive plans require explicit opt-in - evidence: existing PG destructive tests pass.
- [x] Safe schema-plan application and metadata / Backfill and validation failures are rejected - evidence: `postgres_backfill_transformations` failure paths roll back DDL/data, record failed migration, keep active version 2; mismatch/open transaction existing tests pass.
- [x] Safe schema-plan application and metadata / Schema state returns active model and history - evidence: `schema_state` assertions in PG tests return active versions and applied/failed migration history with hashes.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 107 tests total
- `cargo test -p dadl-data` / `cargo test -p dadl-data-postgres` with env: passed (backfills 3, scheduler/planner suites, PG conformance 4)
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget (4 capabilities, 24 scenarios)`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None.

## Residual gaps

- None for this change. Arbitrary expression/script data migrations, computed-field record evaluation/materialization, connection pooling/TLS, permissions/workflows/UI remain follow-ups per `clarify.md` and `docs/data-engine.md` §9.
