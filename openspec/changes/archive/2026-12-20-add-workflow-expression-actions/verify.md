# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-model/src/lib.rs, crates/dadl-analyzer/src/lib.rs, crates/dadl-runtime/src/workflow.rs, crates/dadl-devtools/src/inspect.rs, crates/dadl-runtime/tests/runtime_api.rs, docs/language.md, docs/runtime.md, docs/roadmap.md

Planning fingerprint: `sha256:cca1c6c92a98f4f6a28edfdc2adf37df650c51e361018391c3df1d05bdb53970`

Implementation fingerprint: `sha256:c699d2f590c425e40d0ab14bee85a723535f5584d3fd7399a0e20d9b44ddcadd`

## Acceptance criteria

- [x] Model/analyzer support `set_expressions` with `{expression: "..."}` parsing, policy-environment compilation, target type compatibility, and path-scoped `DADL_INVALID_WORKFLOW` diagnostics - evidence: `validates_workflow_expression_set_actions` valid/invalid cases and canonical JSON assertion.
- [x] Runtime applies literal sets then expression sets in field-name order before guards, converts typed values, and writes atomically; errors return 422 WORKFLOW_VIOLATION - evidence: `workflow_expression_set_actions_apply_before_guards` guard checks computed fields and stores resolution/count; `expr_to_data_value` errors mapped to workflow violation; transaction rollback behavior inherited from update transaction.
- [x] Inspect output merges expressions, docs updated, checks pass - evidence: inspect chain; docs language/runtime/roadmap; checks below.

## OpenSpec scenarios

### dadl-workflows

- [x] Workflow expression set actions / Expression action accepted and applied before guard - evidence: analyzer valid test + runtime test with guard on expression results.
- [x] Workflow expression set actions / Invalid expression action rejected - evidence: analyzer invalid test asserts wrong type, empty expression, unknown field expression, unknown property at paths.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (analyzer 41 tests, runtime_api 14 tests, workspace suites)
- `pnpm --dir apps/website test`: 13 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-workflow-expression-actions --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Expression set values cannot target reference fields or workflow field, matching literal restrictions; expressions evaluate in sorted target-field order.

## Residual gaps

- R-03 audit retention/export/history UI remains a follow-up; non-literal transition actions are implemented.
