# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Actor transport** -> decision: fixed `X-DADL-Actor` request header containing the UUID of a stored record in `permissions.user_entity`; token/JWT/OIDC issuance is out of scope and deployment-supplied.
- **Role resolution** -> decision: read actor record via `StoragePort`, take `role_field` UUID, read role entity record, read `role_name_field` string; `*` in policy role lists grants any authenticated actor with a resolvable role.
- **Default policy** -> decision: if `permissions` is present, default deny for omitted entity/action policies; if `permissions` is absent, preserve existing open behavior and ignore actor header.
- **Action mapping** -> decision: list/read/query -> `read`; create -> `create`; patch -> `update`; delete -> `delete`; `/health` and `/api/model` stay open.
- **Permission errors** -> decision: 401 `UNAUTHENTICATED` for missing/malformed/unknown actor; 403 `FORBIDDEN` for missing policy, missing role, or role mismatch; no data mutation on denial.
- **Record-level filtering** -> decision: v1 enforces entity/action roles only; per-record/field predicates and query pushdown filtering are deferred follow-ups.
- **Model revision** -> decision: permissions content is part of `ApplicationModel`; changing it bumps stored revision via runtime sync with zero entity/field schema changes (same schema plan application path).
- **Example bootstrap** -> decision: Issue Tracker example declares permissions for `role`, `user`, `issue` with `admin`/`member`; initial actor/role records are seeded directly in storage before serving and documented.
- **Role-name field type** -> decision: string-like scalar (`string`, `email`, `text`, or `enum`), non-computed; role names compared as exact strings.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Token/session auth and login | Public deployment | Header identity trusted in v1; token/OIDC deferred | architect |
| Record/field-level authorization | Row filtering | Deferred follow-up | architect |
| Policy predicates/expressions | Dynamic rules | Deferred; static role lists in v1 | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
