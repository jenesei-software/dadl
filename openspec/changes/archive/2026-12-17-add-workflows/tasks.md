# Tasks

## 1. Implementation

- [x] 1.1 Add `WorkflowModel`/`WorkflowTransitionModel` and `ApplicationModel.workflows`; update workspace model constructors; verification: `cargo check --workspace` succeeds.
- [x] 1.2 Implement analyzer `workflows` validation/normalization with `DADL_INVALID_WORKFLOW` diagnostics and tests; verification: analyzer tests pass.
- [x] 1.3 Implement runtime workflow create/update enforcement (initial state, transitions, roles, set actions, errors/rollback) and integrate into API; verification: runtime workflow tests pass.
- [x] 1.4 Extend Issue Tracker example YAML/JSON with `resolution` + `workflows.issue` and add/update in-memory and PostgreSQL tests; verification: runtime, PG, and CLI tests pass.

## 2. Documentation

- [x] 2.1 Update `docs/language.md` with workflows syntax/validation/normalization and out-of-scope wording.
- [x] 2.2 Update `docs/runtime.md` with workflow semantics, errors, and Issue Tracker workflow walkthrough.
- [x] 2.3 Update `docs/data-engine.md` §9 and README status/diagram for workflows and Stage 7 completion.

## 3. Verification

- [x] 3.1 Run quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with `DADL_TEST_DATABASE_URL`; verification: all exit `0`.
- [x] 3.2 Run analyzer/runtime/CLI checks and `node scripts/check-change-size.mjs`; verification: all exit `0`.
- [x] 3.3 Run `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
