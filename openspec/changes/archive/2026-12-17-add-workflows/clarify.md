# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Workflow target** -> decision: root `workflows` keyed by entity name; each workflow targets one non-computed enum field with `initial` state and ordered `transitions` (`from`, `to`, optional `roles`, optional `set`).
- **Create semantics** -> decision: runtime sets workflow field to `initial` when omitted or null on create; explicit non-initial state rejected with 422 `WORKFLOW_VIOLATION`; explicit initial accepted.
- **Update semantics** -> decision: patch without workflow field is unaffected; same-state patch is no-op; changed state must match a declared `(from, to)` transition else 409 `INVALID_TRANSITION`; unknown enum strings remain 422 `CHECK_VIOLATION`.
- **Transition roles** -> decision: optional unique non-empty role-name list checked against resolved actor role using `permissions` actor resolution (`X-DADL-Actor`); `*` wildcard allowed; roles require a `permissions` section in the model; denied role returns 403 `FORBIDDEN`, missing actor 401 `UNAUTHENTICATED`.
- **Transition actions** -> decision: `set` literal assignments to non-computed non-reference fields other than workflow field are applied after transition validation, override any patch value for those fields, and commit atomically with the update; invalid data rolls back.
- **Error codes/status** -> decision: 409 `INVALID_TRANSITION`; 422 `WORKFLOW_VIOLATION`; reuse 401/403 auth and 422 `CHECK_VIOLATION`.
- **Example** -> decision: Issue Tracker `issue.status` workflow `open -> in_progress`, `in_progress -> done` (admin/member, sets `resolution: done`), admin-only `open -> done` (sets `resolution: done`); add optional `resolution` string field.
- **Model revision** -> decision: workflow content is part of `ApplicationModel`; changes bump active revision via runtime startup with zero structural schema changes.
- **Out of scope** -> decision: transition guard expressions, workflow history/audit tables, non-literal actions, record-level permissions/token auth deferred.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Transition guard expressions | Conditional transitions | Deferred; roles + static transitions in v1 | architect |
| Workflow audit/history | Compliance | Deferred; no history table in v1 | architect |
| Non-literal side-effect actions | Integrations | Deferred; literal `set` only | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
