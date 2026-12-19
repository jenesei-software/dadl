# Tasks

## 1. Implementation

- [x] 1.1 Add `guard` to `WorkflowTransitionModel`, analyzer validation/type-checking, and devtools/CLI inspect output; verification: analyzer/devtools tests pass.
- [x] 1.2 Add workflow audit types and `StoragePort` methods with in-memory and PostgreSQL implementations (bootstrap table, atomic append, paged history); update test wrapper storage impls; verification: adapter conformance/pool tests with `DADL_TEST_DATABASE_URL` pass.
- [x] 1.3 Enforce guards in runtime using proposed-record policy context, record audit entries atomically on successful transitions, and add `GET /api/entities/{entity}/{id}/history` with permissions/record-policy checks; verification: new runtime in-memory/PostgreSQL tests pass.
- [x] 1.4 Add comprehensive tests for valid/invalid guards, guard true/false/error, audit rollback/no-audit, history paging/access/not-found, and PostgreSQL persistence; verification: workspace tests pass.
- [x] 1.5 Update docs/README and rebuild website; verification: website test/build pass.

## 2. Documentation

- [x] 2.1 Update `docs/language.md` with transition guard syntax/context/validation; verification: matches analyzer/model behavior.
- [x] 2.2 Update `docs/runtime.md`, `docs/data-engine.md`, `README.md` with guard semantics/errors, history endpoint, audit storage; verification: matches implemented API and tables.

## 3. Verification

- [x] 3.1 Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, strict OpenSpec validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all pass.
