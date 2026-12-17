# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Physical storage mapping for enum/reference/decimal types** → assumption: deferred to the Data Engine change; this change defines logical DADL types only.
- **Stable identifier representation** → assumption: identifiers are deterministic paths derived from names (`entity:<name>`, `field:<entity>.<field>`); physical rename handling belongs to the future schema state layer.
- **Default value on a reference field** → assumption: accepted as a non-empty string identifier and type-checked only statically in the MVP; referential data validation is a Data Engine concern.
- **Future language constructs** → assumption: MVP rejects unknown root/entity/field properties; later versions extend the language through the explicit `version` field.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Exact physical PostgreSQL type mapping | Data Engine schema planning | Deferred to follow-up change; not part of language/CLI slice | architect |
| Computed field semantics and query pushdown | Expression/Data Engine integration | Deferred to follow-up change; computed fields out of MVP scope | architect |
| JSONB extension policy | Storage schema and validation | Deferred to Data Engine change; JSONB not part of authoring language yet | architect |
| Permissions/workflow syntax | Runtime and UI | Deferred to later changes; unknown properties rejected now | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
