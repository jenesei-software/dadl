## Goal

Extend DADL permissions with record-level conditions and field-level visibility/write
rules: action policies accept `{roles, where?, fields?}` in addition to legacy role
lists, runtime evaluates `where` per record (including list/query filtering before
pagination), masks read fields, rejects disallowed writes/queries, and keeps existing
role-only policies backward compatible.

## Context

Permissions currently enforce entity/action role lists only. Users need ownership rules
such as "admins see everything; members only own records" and field restrictions such
as hiding `secret` or preventing client writes to internal fields. The expression
engine and computed/reference infrastructure already support typed conditions; this
change extends the permissions model/analyzer and runtime enforcement across CRUD,
list, and query endpoints.

## In scope / out of scope

### In scope

- Model: `ActionPolicyModel { roles, condition (serialized "where"), fields }` with
  `EntityPolicyModel.actions: BTreeMap<PermissionAction, ActionPolicyModel>` and
  legacy-compatible deserialization of role-name arrays.
- Analyzer validation:
  - action value MAY be role list or mapping with required `roles`, optional `where`
    expression string, optional `fields` list; unknown properties rejected;
  - `where` compiled against policy type environment: stored entity fields, reference
    fields typed with `id` + target stored fields, `actor {id, role}` object, and
    `record_id` string; result MUST be Boolean; rejected on `create`;
  - `fields`: non-empty unique declared field names; computed fields allowed for
    read but rejected for create/update;
  - diagnostics `DADL_INVALID_PERMISSIONS` with exact paths.
- Runtime:
  - compile policy `where` when authorizing action;
  - evaluate per record with stored fields, reference objects including `id`/target
    fields resolved from storage (depth/cycle guarded, null-shaped fallback),
    `actor {id, role}`, `record_id`; false => 403 FORBIDDEN for single
    read/update/delete; list/query fetch matching rows, filter by `where`, then apply
    pagination/total correctly; errors fail closed;
  - field-level read/list/query: filter response `fields` and `computed` to allowed
    names (plus id/version/extra); reject filters/sorts on non-allowed fields 403;
    write responses also masked by read field policy when defined;
  - create/update field allowlists reject client-supplied disallowed fields 403 before
    mutation; workflow `set` assignments still apply after input validation;
  - update/delete evaluate record condition inside the transaction; legacy role-list
    policies allow all records/fields.
- Tests: analyzer valid/invalid rule tests, model legacy/detailed serde test, runtime
  in-memory record/field enforcement test (ownership + admin role condition, read
  masking including computed, query filtering/pagination/total, hidden filter/sort
  rejection, write field/record denial, create/update/delete behavior), existing
  permission/workflow tests updated/passing.
- Docs: `docs/language.md` permissions rules and policy environment; `docs/runtime.md`
  record/field enforcement and 403 behavior; `docs/data-engine.md` status; README
  mention.

### Out of scope

- Computed fields in `where` conditions, nested logical filter DSL in YAML beyond
  expression strings, per-field field-level conditions (only allowlists), audit logs.
- Row-level filtering inside SQL/Postgres query pushdown (runtime filters fetched rows,
  correct pagination but not database-pushed predicates).
- UI hiding of forbidden fields/actions (backend enforcement remains authoritative;
  UI sees masked/denied API responses).

## Acceptance criteria

- [ ] Policy action mapping `{roles, where?, fields?}` validates with policy expression
  environment and field rules; legacy role lists still parse/normalize/deserialize.
- [ ] Runtime record `where` enforcement filters list/query totals/pages and denies
  read/update/delete by 403 without mutation.
- [ ] Runtime field rules mask read/list/query/write responses and reject disallowed
  writes/queries with 403.
- [ ] Existing tests remain green; new tests/docs/SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-record-field-permissions`: runtime record-level conditions and field-level
  read/write enforcement for permission policies.

### Modified Capabilities

- `dadl-permissions`: policy action rule mapping syntax/validation and policy
  expression/field rules.

## Assumptions

- Action mapping syntax: `{roles: [...], where: "<boolean expression>", fields: [...]}`
  (legacy bare role list remains shorthand for `{roles: [...]}`).
- Policy expressions see stored entity fields at root, reference fields as objects
  with `id` plus nested stored target fields, `actor` object with string `id`/`role`,
  and `record_id` string; no computed fields/record extra.
- Read `fields` allowlist filters both stored and computed response maps; omitted
  means all fields. `where` is evaluated against the current stored record for
  read/update/delete; create cannot declare `where`.
- Query/list filtering fetches all matching rows in 1000-row chunks, applies policy
  condition in runtime, then slices requested offset/limit; correct total for runtime
  visibility though not SQL pushdown.
- Ownership expressions compare reference id strings with `actor.id`
  (`owner.id == actor.id`) and role via `actor.role == "admin"`.
