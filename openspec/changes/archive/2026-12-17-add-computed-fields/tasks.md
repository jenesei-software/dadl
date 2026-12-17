# Tasks

## 1. Implementation

- [x] 1.1 Add `FieldModel.computed: Option<String>` with serde skip/default and `is_computed()` in `dadl-model`; verification: existing model tests pass and stored field JSON omits `computed`.
- [x] 1.2 Add analyzer computed-field syntax validation (`id`/`type`/`computed` only, scalar types, non-empty string, new `DADL_INVALID_COMPUTED_FIELD`) and store expression in model; verification: analyzer syntax tests cover valid/invalid declarations.
- [x] 1.3 Add `dadl-expressions`/`dadl-dependencies` to analyzer and implement entity-scoped type environment, expression compilation/type matching (`DADL_INVALID_EXPRESSION`), and computed dependency cycle detection (`DADL_DEPENDENCY_CYCLE`); verification: analyzer tests cover valid computed chains, nested reference paths, syntax/type errors, mismatches, and cycles.
- [x] 1.4 Update schema planner to ignore computed fields and handle stored<->computed transitions as drop/add; verification: planner tests cover initial/rename/removal/transition cases.
- [x] 1.5 Update memory and PostgreSQL adapters (DDL, schema_objects, CRUD validation/defaults/unique/FK, select/row decode) to ignore computed fields and reject computed writes; verification: adapter tests pass and no computed columns are created.
- [x] 1.6 Update memory and PostgreSQL query validation to reject computed filter/sort with `InvalidQuery`; verification: memory + PG tests assert rejection.
- [x] 1.7 Add `examples/computed-fields/dadl.yaml`/`.json` and CLI test for check/print-model; verification: CLI test passes and files validate.

## 2. Documentation

- [x] 2.1 Update `docs/language.md` (computed syntax, type/expression rules, env, storage policy) and `docs/diagnostics.md` (new codes); verification: docs match implemented diagnostics/rules.
- [x] 2.2 Update `docs/data-engine.md` §8/§9 with computed field status/policy; verification: doc reflects virtual storage and deferred evaluation/materialization.

## 3. Verification

- [x] 3.1 Run code quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with `DADL_TEST_DATABASE_URL`; verification: all exit `0`.
- [x] 3.2 Run CLI acceptance checks on `examples/computed-fields` and `/examples/issue-tracker`; verification: valid outputs, identical YAML/JSON models.
- [x] 3.3 Run SDD checks: `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
