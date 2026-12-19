## Goal

Add workflow transition guard expressions and durable workflow transition audit
history across the language, analyzer, storage adapters, and HTTP runtime.

## Context

Workflows currently support static `from`/`to` pairs, role restrictions, and literal
`set` actions. They cannot enforce conditional rules such as requiring an assignee or
other fields before a transition, and successful transitions leave no persisted
history. This change closes both gaps for production runtime workflows.

## In scope / out of scope

### In scope

- Transition `guard` expression syntax in `workflows.<entity>.transitions[]`, validated
  by the analyzer against entity stored fields/reference objects, `actor {id, role}`,
  and `record_id`, and required to evaluate to boolean.
- Runtime guard enforcement on updates: evaluate against the proposed record (current
  values merged with patch and transition `set` values) before mutation; false/error
  returns 422 `WORKFLOW_VIOLATION` and leaves stored data unchanged.
- Persistent transition audit entries in the Data Engine port and both adapters
  (in-memory state and PostgreSQL `_dadl.workflow_audit` table), written in the same
  transaction as the successful transition.
- Runtime history endpoint `GET /api/entities/{entity}/{id}/history` with paging,
  read authorization/record-policy checks, and structured audit entries.
- Devtools inspect output includes transition guards; docs/examples/tests updated.

### Out of scope

- Non-literal transition actions, workflow-driven schema migrations, audit for
  non-workflow-field updates, audit UI/history view in web runtime/Studio, retention
  policies, and audit of failed transition attempts.
- SQL pushdown for permissions/computed queries (separate follow-up change).

## Acceptance criteria

- [ ] Analyzer accepts valid boolean transition guards and rejects invalid/non-boolean
  guard expressions with path-scoped `DADL_INVALID_WORKFLOW` diagnostics.
- [ ] Runtime enforces guards against proposed records/actor context; failed guards
  return 422 `WORKFLOW_VIOLATION` without changing data.
- [ ] Successful state-changing transitions append durable audit entries atomically in
  in-memory and PostgreSQL adapters, including from/to states, actor, and timestamp.
- [ ] `GET /api/entities/{entity}/{id}/history` returns paged audit entries and enforces
  read permissions/record conditions and 404s for unknown entities/records.
- [ ] Existing workflow behavior, tests, fmt/clippy, frontend builds/tests, and
  SDD/OpenSpec checks pass; docs updated.

## Capabilities

### New Capabilities

- `dadl-workflow-audit`: durable workflow transition audit storage, atomic recording,
  history query paging, and runtime history endpoint behavior.

### Modified Capabilities

- `dadl-workflows`: add workflow transition guard declaration validation and runtime
  enforcement semantics.

## Assumptions

- Guard expressions reuse the policy expression environment (stored fields, reference
  objects with `id` + target stored fields, `actor {id, role}`, `record_id`) and
  `DADL_INVALID_WORKFLOW` for authoring diagnostics.
- Failed/false/non-boolean/erroring guards map to existing 422 `WORKFLOW_VIOLATION`;
  undeclared transitions remain 409 `INVALID_TRANSITION` and role denial 403
  `FORBIDDEN`.
- Audit entries are ordered oldest-to-newest by monotonic id; history paging uses
  `limit`/`offset` defaults 50/0.
- History JSON entries expose `id`, `entity`, `record_id`, `from`, `to`, `actor_id`,
  `actor_role`, and `occurred_at` (RFC3339 UTC in memory; PostgreSQL timestamp text).
