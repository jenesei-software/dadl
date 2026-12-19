# Plan

## Approach

1. **Model and analyzer**:
   - add optional `guard: Option<String>` to `WorkflowTransitionModel` (serde default/skip none).
   - analyzer `validate_workflows`: allow `guard` transition property; parse non-empty string; compile with `policy_environment_from_entities(entities, entity_name)`; require `ValueType::Boolean`; emit `DADL_INVALID_WORKFLOW` at `...guard`; preserve guard in model.
   - update `dadl-devtools` inspect transition report (`guard: Option<String>`) and CLI human inspect output; update any struct literals/tests.
2. **Data Engine audit port**:
   - add `crates/dadl-data/src/workflow.rs` with `NewWorkflowAuditEntry`, `WorkflowAuditEntry`, export from `lib.rs`; add `chrono` dependency for memory timestamp.
   - extend `StoragePort` with `append_workflow_audit(&mut self, entry) -> Result<WorkflowAuditEntry, DataError>` and `workflow_history(&mut self, entity, record_id, PageRequest) -> Result<Page<WorkflowAuditEntry>, DataError>`.
   - implement in `InMemoryStorage`: State gains `workflow_audit: Vec<WorkflowAuditEntry>`; append requires transaction, validates entity/record exists, assigns next id, stores timestamp; history validates entity exists, filters/sorts/slices oldest-first.
   - implement in `PostgresStorage`: add `_dadl.workflow_audit` table + index to `BOOTSTRAP_SQL`; append uses pinned transaction client (`require_transaction`), inserts with `app_id` and returns id/timestamp; history validates active entity, runs count/page queries on transaction or checked-out client ordered id ASC with text uuid casts.
   - update `SharedStorage` implementations in runtime tests (`runtime_api.rs`, `security_api.rs`, `record_field_permissions.rs`) to delegate the two new methods.
3. **Runtime guard enforcement**:
   - refactor `policy.rs` context construction into reusable helper (`build_record_context`/condition evaluation) so workflow guards share reference resolution and actor/record context; keep policy behavior identical.
   - make `workflow::apply_update_workflow` async and take `storage`, return `Option<WorkflowTransitionOutcome { from, to }>`; after transition+role checks apply `set` to patch, build proposed record (current fields + patch), compile/check guard if present, evaluate it; false/non-boolean/error => 422 `WORKFLOW_VIOLATION`; return transition outcome.
   - `api.rs::update_transaction`: call async workflow helper; after `storage.update` succeeds, append audit entry via `storage.append_workflow_audit` when transition outcome present (actor id/role from authorization), then commit; any error rolls back.
4. **History endpoint**:
   - route `GET /api/entities/{entity}/{id}/history`; validate entity/id/page params, lock storage, authorize `Read`, fetch current record (404 if missing), evaluate record `where` policy when condition present (403 if false), call `workflow_history(entity,id,page)`, serialize entries as specified.
5. **Tests**:
   - analyzer tests valid/invalid guard declarations (model preservation, non-boolean/invalid path diagnostics).
   - in-memory runtime tests: guard true applies set; guard false/error returns 422 unchanged + no audit; guard uses proposed fields/actor/reference; transition history endpoint ordered/paged; failed/rollback no audit; history 403/404/permission behavior; existing workflow tests updated for async behavior where needed.
   - PostgreSQL integration tests in `crates/dadl-data-postgres`/runtime: audit persisted across storage reconnect, rollback leaves none, history query paging; update `_dadl` table expectation in `postgres_conformance`.
   - devtools inspect/tests/CLI output updates.
6. **Docs/examples**:
   - document guard syntax/semantics and history endpoint in `docs/language.md`, `docs/runtime.md`; add audit/port notes in `docs/data-engine.md`; README feature/endpoint mention; optionally add guard to example/template if tests unaffected (prefer documentation example plus test fixture).
   - rebuild/test website since docs/README bundled.

## Affected files and modules

- `Cargo.toml`, `Cargo.lock`
- `crates/dadl-model/src/lib.rs`
- `crates/dadl-analyzer/src/lib.rs`
- `crates/dadl-devtools/src/inspect.rs`, `crates/dadl-cli/src/main.rs`
- `crates/dadl-data/Cargo.toml`, `src/lib.rs`, `src/workflow.rs`, `src/port.rs`, `src/memory.rs`
- `crates/dadl-data-postgres/src/storage.rs`, `tests/postgres_conformance.rs`
- `crates/dadl-runtime/src/policy.rs`, `src/workflow.rs`, `src/api.rs`, tests
- `docs/language.md`, `docs/runtime.md`, `docs/data-engine.md`, `README.md`

## Documentation impact

- `docs/language.md`: transition `guard` declaration/validation rules and context.
- `docs/runtime.md`: guard runtime semantics/error mapping and `GET .../history` endpoint/response shape.
- `docs/data-engine.md`: audit port methods, in-memory/PostgreSQL `_dadl.workflow_audit` storage.
- `README.md`: workflow guard/history feature note.

## Decisions and alternatives

- Reuse policy expression context for guards → consistent syntax/reference null behavior and no new expression environment.
- Audit via `StoragePort` methods → atomic with update transaction and works in memory/Postgres; alternative runtime-only log fails persistence/rollback requirements.
- Proposed-record guard context → supports guards checking patch/set values; evaluated after role check preserves error precedence.
- History endpoint under entity record path → natural REST grouping and reuses read authorization/record policy.
- Chronological id-ordered history with paging → deterministic audit trail; newest-first can be added later via query param.

## Compatibility, risks, and rollback

- **Compatibility:** optional `guard` serde default keeps existing models/canonical JSON; existing transitions without guard behave unchanged; new StoragePort methods require test wrapper updates but runtime API additions are additive.
- **Risk: async borrows around storage in update transaction** → keep workflow helper calls isolated before update/audit; compile-test and run PostgreSQL/in-memory tests.
- **Risk: guard reference resolution duplicates policy logic** → extract shared context helper and add policy regression tests.
- **Risk: Postgres bootstrap table expectation/restart ordering** → update bootstrap SQL `IF NOT EXISTS`, update conformance table list, test existing DB restart.
- **Risk: audit atomicity on Postgres** → append using pinned transaction connection; integration test rollback/failed transition no entry.
- **Rollback:** remove guard field/validation/evaluation, audit methods/table/endpoint/tests/docs; no destructive schema changes to app tables (only additive `_dadl.workflow_audit` table).

## Open assumptions

- `clarify.md` decisions apply; no audit retention/UI in this change.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`
- `pnpm --dir apps/website test` and `pnpm --dir apps/website build`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
