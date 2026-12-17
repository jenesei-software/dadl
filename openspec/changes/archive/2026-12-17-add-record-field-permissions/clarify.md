# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Rule syntax** -> decision: action policy accepts legacy `[roles]` sequence or mapping `{roles: [...], where: "<expr>"?, fields: [names]?}`; unknown mapping keys invalid; normalized model uses `ActionPolicyModel { roles, where/condition, fields }` with legacy deserialization support for stored models.
- **Policy expression environment** -> decision: stored entity non-computed fields at root; reference fields typed/evaluated as objects with `id: String` plus recursive target stored fields (null shape with id Null fallback); `actor` object `{id: String, role: String}`; `record_id` String; condition result MUST be Boolean; `where` rejected on `create`; computed fields not visible in policy expressions.
- **Validation paths/errors** -> decision: all policy/rule issues use `DADL_INVALID_PERMISSIONS` at `permissions.policies.<entity>.<action>[.roles|.where|.fields[.index]|unknown]`; fields must be declared/non-empty/unique; computed fields allowed in read/list fields only (rejected create/update).
- **Record enforcement** -> decision: authorize roles first; compile `where` once per request; evaluate per record against current stored record (read/update/delete) or all storage-matching rows (list/query); false/error -> 403 FORBIDDEN (fail closed); update/delete check inside transaction after concurrency version check; list/query fetch matching rows in 1000 chunks using filter/sort, filter policy, then slice requested offset/limit and total=filtered count; no SQL pushdown.
- **Field enforcement** -> decision: read/list/query output masks `fields` and `computed` maps to `fields` list (id/version/extra always kept); filters/sorts on non-listed fields return 403 FORBIDDEN; create/update reject client fields outside action `fields` with 403 before transaction/workflow; workflow `set` fields applied afterwards; write responses masked by read policy fields for actor role (all hidden if read denied/absent); legacy role lists have `fields=None`/`condition=None` -> full access.
- **Backward compatibility** -> decision: existing role-list policy models deserialize to `ActionPolicyModel` with no where/fields; canonical comparison still skips schema migration; existing tests/examples unchanged.
- **Out of scope** -> decision: policy conditions on computed fields, field-level condition expressions, SQL-level row predicate pushdown, audit logging, UI permission hints.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| SQL pushdown of policy predicates | Large datasets/performance | Runtime filters fetched rows with correct pagination/total; pushdown deferred | architect |
| Policy expression on computed/extra fields | Rule richness | Stored fields + refs/actor/record_id only | architect |
| Field-specific conditions | Fine-grained access | Allowlist fields only | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
