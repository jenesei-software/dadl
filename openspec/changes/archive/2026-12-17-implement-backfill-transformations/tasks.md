# Tasks

## 1. Implementation

- [x] 1.1 Add `BackfillTransformation` enum and `SchemaChange.transformation` with plan-hash coverage in `dadl-data`; verification: DTO/hash tests pass.
- [x] 1.2 Add `SchemaPlanner::plan_with_backfills` attaching transformations for safe Type/Required/Unique/Values/Target/AddField rules; verification: planner tests assert transformations and distinct hashes.
- [x] 1.3 Update memory adapter capabilities/class matching and implement backfill execution for safe conversions, FillWith/FillNulls, unique/enum/FK validation with atomic failure; verification: memory backfill tests pass.
- [x] 1.4 Update PostgreSQL adapter capabilities/class matching and implement transactional backfill DDL/DML for AddField fill, type conversion, required fill, unique constraint, enum check, and FK replacement with rollback/history; verification: PostgreSQL backfill tests pass.
- [x] 1.5 Update existing tests that assert backfill unsupported and add new memory/PG backfill success + failure tests; verification: `cargo test --workspace` with PG env passes.

## 2. Documentation

- [x] 2.1 Update `docs/data-engine.md` §7/§9 with backfill transformations, capabilities, and remaining follow-ups; verification: docs match implemented DTO/planner/adapter behavior.

## 3. Verification

- [x] 3.1 Run code quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with `DADL_TEST_DATABASE_URL`; verification: all exit `0`.
- [x] 3.2 Run crate tests: `cargo test -p dadl-data` and `cargo test -p dadl-data-postgres`; verification: all pass.
- [x] 3.3 Run SDD checks: `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
