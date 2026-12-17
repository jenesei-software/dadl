# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-model/**, crates/dadl-analyzer/**, crates/dadl-runtime/**, crates/dadl-data/**, crates/dadl-data-postgres/**, examples/issue-tracker/**, docs/**, README.md

Planning fingerprint: `sha256:d6e75398cf9e68120328652b08e276cdd349141f2c81acfe57ffece4a90e53fa`

Implementation fingerprint: `sha256:522d7924ab88611d3580f0be65a4de6fe103d52a28db1c8469e9bd6d1ac406be`

## Acceptance criteria

- [x] `workflows` parses, validates, normalizes in canonical JSON, and invalid configurations produce path-scoped `DADL_INVALID_WORKFLOW` diagnostics - evidence: model types and canonical JSON assertion in `validates_and_normalizes_workflows`; invalid state/reference tests `rejects_invalid_workflow_states` and `rejects_invalid_workflow_roles_and_set_actions`; CLI YAML/JSON parity tests pass with workflow section.
- [x] Runtime create/update enforces initial state, declared transitions, transition roles, and `set` actions with 409 `INVALID_TRANSITION` / 422 `WORKFLOW_VIOLATION` (and 401/403/422 for auth/enum as applicable) and no mutation on failure - evidence: `workflow_enforcement_and_role_rules`, `workflow_actions_apply_without_permissions`, lifecycle workflow updates; PG vertical slice verifies admin transition set action and member transition denial; unchanged assertions verify no mutation.
- [x] Models without workflows keep existing behavior and all existing tests pass - evidence: custom-model runtime tests without workflows unchanged; workspace suite passes 125 tests.
- [x] Issue Tracker example defines the workflow and tests cover transition actions and refusals in-memory and against PostgreSQL - evidence: `examples/issue-tracker/dadl.yaml`/`.json` `resolution` field + `workflows.issue`; `issue_tracker_crud_computed_query_lifecycle`, `workflow_enforcement_and_role_rules`, `postgres_issue_tracker_vertical_slice_and_restarts`.
- [x] Documentation and all workspace/SDD checks pass - evidence: language/runtime/data-engine/README updates; fmt/clippy/test/openspec/sdd-state pass.

## OpenSpec scenarios

### dadl-workflows

- [x] Workflow declaration and state validation / Valid workflow declaration - evidence: `validates_and_normalizes_workflows` asserts field, initial, ordered transitions, roles, set values and canonical JSON `workflows`.
- [x] Workflow declaration and state validation / Invalid workflow states or fields - evidence: `rejects_invalid_workflow_states` asserts diagnostics for unknown entity, unknown property, computed field, invalid initial/default mismatch, self-transition, duplicate pair, unknown transition state.
- [x] Workflow transition roles and set actions / Valid transition roles and set actions - evidence: `validates_and_normalizes_workflows` preserves roles and `resolution: done` assignment; runtime transition applies flag/score set actions.
- [x] Workflow transition roles and set actions / Invalid role or action declarations - evidence: `rejects_invalid_workflow_roles_and_set_actions` asserts roles-without-permissions, empty roles, workflow-field/computed/unknown/reference/wrong-type set targets diagnostics.
- [x] Runtime workflow enforcement / Workflow create initializes state - evidence: issue create without status yields `open`; article create yields `draft`; explicit non-initial status/done and state/published return 422 `WORKFLOW_VIOLATION`.
- [x] Runtime workflow enforcement / Invalid transition rejected - evidence: issue in_progress -> open returns 409 `INVALID_TRANSITION`; article published -> draft 409; stored record unchanged assertions pass.
- [x] Runtime workflow enforcement / Transition roles and set actions apply - evidence: member in_progress -> done and admin open -> done store `resolution: done`; article draft -> published stores flag true/score 10; PG admin open -> done stores resolution done.
- [x] Runtime workflow enforcement / Unauthorized transition role rejected - evidence: member open -> done returns 403 `FORBIDDEN` in memory and PostgreSQL with version/status unchanged.
- [x] Runtime workflow enforcement / Models without workflows keep existing behavior - evidence: `workflow_actions_apply_without_permissions` article non-workflow field and custom-model tests without workflows continue to pass.

### dadl-language

- [x] Document root and versioning / Valid minimal document - evidence: analyzer and CLI valid-document tests pass.
- [x] Document root and versioning / Invalid root structure - evidence: unknown root tests pass; `workflows` root key accepted through validated section.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 125 tests total
- `cargo test -p dadl-analyzer`: 27 passed
- `cargo test -p dadl-runtime` with env: runtime_api 11 passed, postgres_runtime 1 passed
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`: passed; CLI tests 11 passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. Workflow `set` actions are restricted to literal assignments on non-computed non-reference fields; guard expressions, non-literal actions, and audit history are explicitly deferred in `clarify.md`.

## Residual gaps

- None for this change. Transition guard expressions, workflow audit/history, record/field permission filtering, token/JWT/OIDC auth, CORS/TLS, pooling/reconnect, and UI/Studio remain follow-ups.
