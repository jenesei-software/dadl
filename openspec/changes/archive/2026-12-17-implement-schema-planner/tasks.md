# Tasks

## 1. Implementation

- [x] 1.1 Extend `dadl-data` schema DTOs with `FieldChange`, `RenameEntity`, `RenameField`, and `AlterField` and re-export them; verification: `cargo check -p dadl-data` succeeds.
- [x] 1.2 Implement `SchemaPlanner::plan` in `crates/dadl-data/src/schema_planner.rs` with stable-id matching, entity/field renames vs drop/create, add/drop classification, type conversion matrix, metadata classification, deterministic ordering, and plan hash; verification: planner unit tests cover all classification scenarios.
- [x] 1.3 Update `InMemoryStorage` to apply planner-generated rename and AlterField changes (additive default/required relax, destructive type replacement with opt-in) while still rejecting backfill; verification: memory conformance tests pass.
- [x] 1.4 Update `PostgresStorage`/DDL helpers to execute `RenameEntity`, `RenameField`, additive `AlterField` (`SET/DROP DEFAULT`, `DROP NOT NULL`), and destructive `AlterField(Type)` column replacement under opt-in; verification: unit + PostgreSQL integration tests pass.
- [x] 1.5 Add planner unit tests, memory adapter tests, and a PostgreSQL planner/rename conformance test preserving data and updating `_dadl.schema_objects`; verification: `cargo test -p dadl-data` and `cargo test -p dadl-data-postgres` pass with PostgreSQL env.

## 2. Documentation

- [x] 2.1 Update `docs/data-engine.md` §7/§9 with implemented planner behavior, type conversion matrix, ordering, rename execution, and remaining backfill/pooling/TLS follow-ups; verification: doc matches implemented planner rules and tests.

## 3. Verification

- [x] 3.1 Run code quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with `DADL_TEST_DATABASE_URL`; verification: all exit `0`.
- [x] 3.2 Run isolated crate tests: `cargo test -p dadl-data` and `cargo test -p dadl-data-postgres`; verification: planner, memory, PostgreSQL tests pass.
- [x] 3.3 Run SDD checks: `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
