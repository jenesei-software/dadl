# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Syntax** -> decision: computed field is a normal field mapping with required scalar `type`, required `computed: "<expression>"`, optional `id`; constraints `required`/`unique`/`values`/`target`/`default` and types `enum`/`reference` are rejected.
- **Type checking** -> decision: result type must equal declared type; `email`/`text` map to expression `String`, `date`->`Date`, `datetime`->`DateTime`, plus Integer/Decimal/Boolean/String.
- **Entity expression environment** -> decision: same-entity fields are root variables (including computed fields with declared types); reference fields expose nested `Object` types from target entities with a visited-entity guard to prevent infinite recursion; cross-entity paths are external inputs for cycle detection.
- **Dependency validation** -> decision: one `DependencyGraph` per entity over computed field names; cycles/self-cycles produce `DADL_DEPENDENCY_CYCLE`; compiled/type errors produce `DADL_INVALID_EXPRESSION`; disallowed computed syntax produces `DADL_INVALID_COMPUTED_FIELD`.
- **Model representation** -> decision: `FieldModel.computed: Option<String>` serialized as `computed` only when present; stored fields keep existing behavior/canonical JSON.
- **Storage policy** -> decision: planner ignores computed fields (no columns/renames/changes); stored->computed is destructive drop, computed->stored is add; DDL/schema_objects/CRUD ignore computed; queries reject computed filter/sort with `InvalidQuery`.
- **Evaluation scope** -> decision: Data Engine records contain stored fields only in this slice; evaluating/attaching computed values on reads and materialization remain follow-ups.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Evaluating computed fields into returned records | Runtime read/write computed values | Deferred runtime integration follow-up | architect |
| Cross-entity computed dependencies | Dependency graph across references | Deferred; nested paths are external inputs now | architect |
| Computed materialization/query pushdown | Filtering/sorting computed values | Deferred; v1 rejects computed queries | architect |
| Permissions/workflows/UI integration | Runtime use of computed values | Deferred follow-ups | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
