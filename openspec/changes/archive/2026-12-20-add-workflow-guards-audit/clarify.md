# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Guard evaluation context** -> decision: reuse the policy expression environment (`policy_type_environment`) of stored entity fields, reference objects (`id` + target stored fields), `actor {id, role}`, and `record_id`; evaluate against the proposed record after applying client patch fields and transition `set` values, resolving references from storage. `actor` is populated from the authenticated actor when permissions are enabled and uses null id/role otherwise.
- **Guard failure mapping** -> decision: false, non-boolean, or expression evaluation error returns 422 `WORKFLOW_VIOLATION` with a clear message; storage lookup errors propagate as runtime storage errors. Guard evaluation runs only after transition lookup and role checks, so undeclared transitions remain 409 `INVALID_TRANSITION` and disallowed roles 403 `FORBIDDEN`.
- **Guard authoring diagnostics** -> decision: analyzer reports `DADL_INVALID_WORKFLOW` at `workflows.<entity>.transitions[<index>].guard` for unknown property handling, non-string/empty values, compile failures, and non-boolean result types. Model `WorkflowTransitionModel` gains optional `guard` with serde skip-none and canonical JSON compatibility.
- **Audit storage contract** -> decision: add `NewWorkflowAuditEntry`/`WorkflowAuditEntry` types and `append_workflow_audit`/`workflow_history` methods to `StoragePort`; update `InMemoryStorage`, `PostgresStorage`, and test wrapper implementations. In-memory state holds a vector in `State` with monotonic ids and RFC3339 UTC timestamps via `chrono`; PostgreSQL bootstraps `_dadl.workflow_audit` with bigserial id, app_id FK, entity, record_id, from_state, to_state, nullable actor_id/actor_role, occurred_at default now(), and an index on (app_id, entity, record_id, id). Append requires an active transaction; history reads committed/transaction state.
- **Audit ordering/paging** -> decision: chronological ascending by entry id; history paging uses `limit`/`offset` defaults 50/0 and `PageRequest::MAX_LIMIT` validation consistent with other queries. Runtime history response items use keys `id`, `entity`, `record_id`, `from`, `to`, `actor_id`, `actor_role`, `occurred_at`.
- **Audit recording point** -> decision: only state-changing declared transitions that pass guard/role/set and record update commit append one audit entry inside the same update transaction; create with initial state, same-state patches, non-workflow patches, failed transitions, and rollbacks produce no entry. Audit failure rolls back the update.
- **History authorization** -> decision: endpoint requires entity existence (404 unknown entity), record existence (404 missing), `read` permission authorization (401/403 as existing), and evaluates record `where` condition on the current record when present (403 if false). It does not apply read `fields` masking because history is metadata; unknown entity returns 404 before storage access.
- **Devtools/examples/docs** -> decision: `inspect` output gains optional `guard` on transitions; add a guard demonstration to workflow docs/tests (avoid changing existing Issue Tracker transition behavior unless tests updated). Update `docs/language.md`, `docs/runtime.md`, `docs/data-engine.md`, `README.md` where relevant. Website raw docs rebuild/test required.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Audit retention/export | Long-term storage growth | Out of scope; no retention policy in this change | architect |
| Workflow audit UI | User seeing history | API only; web runtime/Studio UI follow-up | architect |
| Audit of failed attempts | Security forensics | Out of scope per spec | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
