# Plan

## Approach

1. **Model DTOs** (`crates/dadl-model/src/lib.rs`):
   - add `WorkflowModel { field, initial, transitions }` and
     `WorkflowTransitionModel { from, to, roles: Option<Vec<String>>, set:
     BTreeMap<String, DefaultValue> }`;
   - add `ApplicationModel.workflows: BTreeMap<String, WorkflowModel>` with serde
     default/skip empty;
   - update workspace constructors (`workflows: BTreeMap::new()`).
2. **Analyzer** (`crates/dadl-analyzer/src/lib.rs`):
   - allow optional `workflows` root key;
   - add `validate_workflows(value, entities, has_permissions)`: mapping shape,
     entity/field existence, non-computed enum field, initial/default validation,
     non-empty transitions with valid distinct states and unique pairs, roles
     validation (requires permissions), `set` field/literal validation via typed
     literal helper rejecting reference/workflow field/computed;
   - record normalized workflows preserving transition order; emit
     `DADL_INVALID_WORKFLOW` at precise paths; add analyzer tests.
3. **Runtime workflow module** (`crates/dadl-runtime/src/workflow.rs`, `error.rs`,
   `api.rs`, `lib.rs`):
   - `apply_create_workflow(model, entity, fields)`: set initial when missing/null,
     accept initial, reject other values 422 `WORKFLOW_VIOLATION`;
   - `apply_update_workflow(model, entity, current, patch, actor)`: validate enum
     value (`CHECK_VIOLATION`), no-op same state, find transition else 409
     `INVALID_TRANSITION`, check roles (401/403), apply `set` literals overriding
     patch fields;
   - add `ApiError::invalid_transition` (409) and `workflow_violation` (422);
   - integrate into `create_entity` and transactional update path (read current
     record in transaction, validate version, enforce workflow, storage.update,
     commit/rollback).
4. **Issue Tracker example**:
   - add optional `resolution` string field to `issue` in YAML/JSON;
   - add `workflows.issue` with open/in_progress/done transitions and `set` actions;
   - update CLI example expectations if needed.
5. **Tests**:
   - analyzer valid workflow normalized; invalid fields/states/pairs; invalid
     roles/set cases with path diagnostics;
   - runtime in-memory: create initial/default behavior + explicit wrong state,
     valid transitions and `set` action, invalid transition 409 unchanged, member vs
     admin transition role 403 unchanged, unknown enum 422, model without workflows;
   - adapt Issue Tracker lifecycle tests (create currently uses status done; update to
     transition through workflow; status expected open after create);
   - PostgreSQL runtime test patches open -> done as admin and verifies `resolution`
     set + workflow rejection for invalid transition; permissions tests still pass.

## Affected files and modules

- `crates/dadl-model/src/lib.rs`
- `crates/dadl-analyzer/src/lib.rs`
- `crates/dadl-runtime/src/{lib,workflow,error,api}.rs`
- `crates/dadl-runtime/tests/{runtime_api,postgres_runtime}.rs`
- `crates/dadl-data/**`, `crates/dadl-data-postgres/**` test constructors
- `examples/issue-tracker/dadl.yaml`, `dadl.json`
- `docs/language.md`, `docs/runtime.md`, `docs/data-engine.md`, `README.md`

## Documentation impact

- `docs/language.md`: document optional root `workflows` syntax/validation/normalized
  shape; update out-of-scope wording.
- `docs/runtime.md`: workflow create/update semantics, transition roles/actions,
  error codes/statuses, Issue Tracker workflow walkthrough.
- `docs/data-engine.md` §9: mark workflows implemented (Stage 7 complete) and list
  remaining follow-ups.
- `README.md`: update intro/diagram API description for permissions + workflows.

## Decisions and alternatives

- **Root entity-keyed workflows** -> matches permissions mapping style and avoids
  new references in entity fields.
- **Literal `set` only** -> deterministic, statically validated, no arbitrary code;
  guard expressions/side effects deferred.
- **Reuse permissions actor resolution** -> transitions roles reuse `X-DADL-Actor`
  without duplicate config; roles require permissions section.
- **Transactional enforcement** -> current record read and workflow check happen in
  the update transaction; any violation rolls back without mutation.
- **Explicit initial enforcement** -> prevents bypassing state machines via create.

## Compatibility, risks, and rollback

- **Compatibility:** models without workflows unchanged; existing example tests
  updated because Issue Tracker now starts issues in `open` and rejects arbitrary
  initial states.
- **Risk: bypass via create/update** -> create validates initial and update validates
  every state change; tests cover both plus no-mutation assertions.
- **Risk: `set` invalid literal** -> analyzer validates types/enums/date formats;
  runtime still storage-validates final record.
- **Rollback:** remove workflow model/analyzer/runtime checks and example workflow
  section; no storage schema changes.

## Open assumptions

- `clarify.md` records semantics for create/update, roles, set actions, error codes,
  example workflow, and deferrals.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`
- `cargo test -p dadl-analyzer` / `cargo test -p dadl-runtime`
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
