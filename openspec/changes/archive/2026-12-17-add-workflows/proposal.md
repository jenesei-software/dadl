## Goal

Implement the workflows half of Stage 7: declarative state-machine workflows with
transition role rules and transition actions in the DADL model/analyzer, runtime
enforcement on Issue Tracker create/update endpoints with structured workflow errors,
and example/docs coverage.

## Context

Permissions (`add-permissions`) are implemented: role-based entity/action policies,
actor resolution via `X-DADL-Actor`, and 401/403 errors. Stage 7 of `docs/concept.md`
also requires states, transitions, transition actions, and business rules. The Issue
Tracker example already has an enum `status` and is a natural workflow target.

This change adds an optional root `workflows` mapping keyed by entity, compiled and
validated by the analyzer, enforced by `dadl-runtime` on create/patch, and demonstrated
with an Issue Tracker `open -> in_progress -> done` state machine.

## In scope / out of scope

### In scope

- Model types `WorkflowModel` and `WorkflowTransitionModel` with optional
  `ApplicationModel.workflows` (deterministic canonical JSON).
- Analyzer validation: workflow entity exists; `field` is a non-computed enum;
  `initial` is a declared enum value (and matches enum default when present);
  transitions have distinct valid `from`/`to` states with unique pairs; optional
  unique non-empty `roles` requiring a permissions section; optional `set` literal
  assignments to declared non-computed non-reference fields other than the workflow
  field with type/enum/date validation. Path-scoped `DADL_INVALID_WORKFLOW` diagnostics.
- Runtime workflow enforcement:
  - create sets `initial` when workflow field is omitted/null; rejects other values
    with 422 `WORKFLOW_VIOLATION`;
  - patch validates enum state values (`CHECK_VIOLATION` for unknown enum values),
    no-op state updates pass, changed state requires declared transition else 409
    `INVALID_TRANSITION`;
  - transition `roles` checked against resolved actor role (`*` wildcard allowed,
    401/403 as permissions);
  - transition `set` assignments applied atomically to the patch, overriding patch
    values; failures roll back with no mutation.
- Issue Tracker example YAML/JSON: add optional `resolution` string field and `issue`
  workflow (`open -> in_progress`, `in_progress -> done` set `resolution: done`, admin
  `open -> done` set `resolution: done`).
- Runtime in-memory and PostgreSQL tests for initialization, valid transitions/actions,
  invalid transition/state, role restrictions, and no mutation on failure.
- Docs: `docs/language.md`, `docs/runtime.md`, `docs/data-engine.md`, README diagram.

### Out of scope

- Workflow triggers/actions beyond literal field `set` (no side effects, external
  calls, or linked-record mutations), transition guard expressions, and workflow
  history/audit tables.
- Record-level permission predicates, token auth, UI/Studio.

## Acceptance criteria

- [ ] `workflows` parses, validates, normalizes in canonical JSON, and invalid
  configurations produce path-scoped `DADL_INVALID_WORKFLOW` diagnostics.
- [ ] Runtime create/update enforces initial state, declared transitions, transition
  roles, and `set` actions with 409 `INVALID_TRANSITION` / 422 `WORKFLOW_VIOLATION`
  (and 401/403/422 for auth/enum as applicable) and no mutation on failure.
- [ ] Models without workflows keep existing behavior and all existing tests pass.
- [ ] Issue Tracker example defines the workflow and tests cover transition actions
  and refusals in-memory and against PostgreSQL.
- [ ] Documentation and all workspace/SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-workflows`: workflow declaration/validation and runtime state-machine
  enforcement with roles and transition actions.

### Modified Capabilities

- `dadl-language`: optional root `workflows` section allowed.

## Assumptions

- Workflows target one non-computed enum field per entity and are keyed by entity name.
- Transition role checks reuse `permissions` actor resolution (`X-DADL-Actor`) and are
  only valid when a permissions section is declared.
- Transition `set` only assigns literal values to non-reference scalar/enum fields;
  computed/reference/workflow-field assignment is rejected statically.
- Workflow changes are model-content changes that bump runtime schema revision with
  no structural schema changes, like permissions.
