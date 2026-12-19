# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-model/**, crates/dadl-analyzer/**, crates/dadl-devtools/**, crates/dadl-cli/**, crates/dadl-data/**, crates/dadl-data-postgres/**, crates/dadl-runtime/**, docs/language.md, docs/runtime.md, docs/data-engine.md, README.md

Planning fingerprint: `sha256:9412a8be41df6d63a23a544a757c7ce7ba59110c4304c57be7fcdd51e8e2eca1`

Implementation fingerprint: `sha256:6eccea064ac8e58d2a4aea53d12b891bf7ef99e49d33a95fa8d1f8bdd206dc10`

## Acceptance criteria

- [x] Analyzer accepts valid boolean transition guards and rejects invalid/non-boolean guard expressions with path-scoped `DADL_INVALID_WORKFLOW` diagnostics - evidence: `WorkflowTransitionModel.guard` optional serde field; analyzer compiles guard in policy environment/type-checks boolean; `validates_and_normalizes_workflows` asserts preserved guard; `rejects_invalid_workflow_guards` asserts diagnostics at `workflows.issue.transitions.{0..3}.guard`; CLI `inspect_reports_workflow_guards` asserts human/JSON output.
- [x] Runtime enforces guards against proposed records/actor context; failed guards return 422 `WORKFLOW_VIOLATION` without changing data - evidence: `runtime_api::workflow_guards_and_audit_history` asserts unassigned guard failure 422 unchanged, assigned proposed patch passes, member actor-role guard failure 422 unchanged, admin passes; guard runs after role/transition checks in workflow helper.
- [x] Successful state-changing transitions append durable audit entries atomically in in-memory and PostgreSQL adapters, including from/to states, actor, and timestamp - evidence: runtime test verifies two entries with actor id/role and occurred_at; PostgreSQL `postgres_runtime` verifies audit history before/after restart and only one entry despite denied transitions; `postgres_pool_tls::workflow_audit_is_transactional_and_paged_in_postgres` covers rollback omission, paging, actor metadata; `failed_transaction_discards_workflow_audit` covers in-memory rollback/no-audit; bootstrap table expectation updated.
- [x] `GET /api/entities/{entity}/{id}/history` returns paged audit entries and enforces read permissions/record conditions and 404s for unknown entities/records - evidence: runtime test asserts 401 missing actor, 403 member record-policy denial, 200 chronological items, limit/offset paging, 404 missing record/unknown entity; audit JSON keys asserted.
- [x] Existing workflow behavior, tests, fmt/clippy, frontend builds/tests, and SDD/OpenSpec checks pass; docs updated - evidence: fmt check passed, clippy workspace passed, `cargo test --workspace` with PostgreSQL env passed all targets, website 10 tests + build passed, docs updated.
- [x] Docs updated for guards/audit/history - evidence: `docs/language.md`, `docs/runtime.md`, `docs/data-engine.md`, `README.md` updated.

## OpenSpec scenarios

### dadl-workflows

- [x] Workflow transition guard expressions / Valid guard declaration - evidence: analyzer test valid guard preserved; devtools inspect test.
- [x] Workflow transition guard expressions / Invalid guard declarations - evidence: `rejects_invalid_workflow_guards` covers empty, non-string, unknown field, non-boolean paths.
- [x] Runtime workflow guard enforcement / Guard allows transition - evidence: runtime test admin patch with assignee + status passes guard and audit; done transition guard actor role passes and applies `set` resolution.
- [x] Runtime workflow guard enforcement / Guard rejects transition - evidence: runtime test unassigned guard false 422 and member actor-role guard false 422 leave version/fields unchanged and no audit.
- [x] Runtime workflow guard enforcement / Guards run after transition and role checks - evidence: existing workflow role/transition tests still pass; guard code path runs after transition lookup and role check.

### dadl-workflow-audit

- [x] Durable workflow transition audit / Successful transition records audit atomically - evidence: runtime, PostgreSQL runtime, and PostgreSQL pool/audit tests assert persisted entries with actor/timestamp/from/to.
- [x] Durable workflow transition audit / Failed or rolled-back transition leaves no audit - evidence: failed guard runtime test history total stays 0/1; in-memory and PostgreSQL rollback tests assert no entry and rolled-back record NotFound.
- [x] Workflow history storage query / History query returns ordered paged entries - evidence: in-memory runtime pagination test and PostgreSQL `PageRequest(1,1)` audit test assert total/order/limits; Postgres test verifies monotonic ids across two entries.
- [x] Workflow history HTTP endpoint / History endpoint enforces access and not-found rules - evidence: runtime test asserts 401/403/404 for missing actor, record policy denial, missing record, unknown entity; successful history response shape asserted.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed (all targets; analyzer 33, runtime_api 13, postgres runtime/audit tests passed)
- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-workflow-guards-audit --type change --strict --no-interactive`: valid
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after marking tasks complete with matching fingerprints

## Specification deviations

- None. Audit UI, retention, and non-literal actions remain out of scope per proposal/clarify.

## Residual gaps

- Workflow audit UI/retention, audit of failed attempts, and non-literal transition actions remain follow-ups; SQL pushdown for permissions/computed queries is the next separate change.
