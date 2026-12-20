# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Runtime handler** -> decision: in `history_entity`, read `params.get("format").map(String::as_str).unwrap_or("json")`; match `"json"` => existing JSON response, `"csv"` => fetch page same way then `csv_history(&page.items)` -> response with `Content-Type: text/csv; charset=utf-8` and `Content-Disposition: attachment; filename="<entity>-<id>-history.csv"` (sanitize entity/id already safe path chars/UUID), other => Err(ApiError::invalid_query(format!("unsupported history format `{format}`; expected json or csv"))). CSV escape values containing comma/quote/newline/CR by quoting and doubling quotes; empty optionals -> empty fields.
- **Tests** -> decision: add runtime_api test within `workflow_guards_and_audit_history` after paged JSON: direct oneshot GET `{history_uri}?format=csv` with x-dadl-actor admin, assert 200/content-type starts text/csv/content-disposition attachment/header + rows `open,in_progress` + actor_id/admin; call `?format=xml` via call_as_actor assert 400 INVALID_QUERY. Existing JSON/403/401 history assertions unchanged.
- **Docs/roadmap** -> decision: docs/runtime history endpoint table/notes add CSV export; docs/roadmap R-03 note export done, retention/history UI remain.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Audit retention policy/cleanup | Old audit rows | Follow-up | architect |
| History UI in web runtime | Interactive view | Follow-up | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
