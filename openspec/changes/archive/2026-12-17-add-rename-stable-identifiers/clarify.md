# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Syntax** -> decision: optional `id` string property on entity and field mappings, alongside existing properties; absent means backward-compatible derived id.
- **Id format** -> decision: explicit id slug MUST match `^[a-z][a-z0-9_-]*$`; normalized ids keep existing kind prefixes (`entity:<id>`, `field:<id>`).
- **Derived id compatibility** -> decision: omitted ids continue to produce `entity:<entity_name>` and `field:<entity_name>.<field_name>` exactly; existing documents/models do not change.
- **Uniqueness scope** -> decision: normalized entity ids are unique across all entities (explicit+derived); normalized field ids are unique across all fields (explicit+derived); collisions report `DADL_DUPLICATE_ID` at the explicit `.id` path or entity/field path for derived collisions.
- **Physical naming** -> decision: explicit ids do not change physical table/column names or references; they provide stable logical identity consumed by model and `_dadl.schema_objects`.
- **Diagnostics** -> decision: new stable codes `DADL_INVALID_ID` (format) and `DADL_DUPLICATE_ID` (collision); non-string id remains `DADL_INVALID_TYPE`.
- **Planner scope** -> decision: automatic schema-planner diff/rename execution in `dadl-data-postgres` remains a follow-up planner change; this change completes language/model stable identity support.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Schema planner rename execution | Physical `ALTER TABLE/COLUMN RENAME` preserving data | Deferred planner follow-up; model now carries stable ids for it | architect |
| Migration of already-created name-derived schemas to explicit ids | Upgrade path for existing apps | Deferred; new explicit ids apply to new models and future schema state updates | architect |
| Computed fields/permissions/workflows | Not part of language stable ids | Deferred to separate changes | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
