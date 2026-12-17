# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Node naming** -> decision: node names are dotted expression-visible paths (matching `CompiledExpression::references()`, e.g. `issue.subtotal`); computed values are inserted into nested `Object` context paths.
- **Graph inputs** -> decision: `DependencyGraph::build` accepts already compiled expressions; compilation/recompilation on definition change is caller-owned.
- **Internal vs external** -> decision: a reference path present in node names is an internal dependency; other references are external inputs mapped to directly dependent nodes.
- **Topological order** -> decision: Kahn's algorithm with `BTreeSet` ready queue for lexicographic deterministic tie-break; cycle error reported with deterministic cycle path including repeated start node.
- **Incremental updates** -> decision: `recompute(state, updates)` takes `(external_path, ExprValue)` pairs; exact or prefix match against external inputs invalidates direct dependents then transitive closure in topological order; base context and computed values update atomically on success only.
- **Unknown inputs** -> decision: an update path matching no external input (exact/prefix) returns `DependencyError::UnknownInput`; no state mutation.
- **Computed paths in context** -> decision: nested path insertion clones/updates root `Object` values so downstream expressions can reference computed fields as normal dotted paths.
- **Scope** -> decision: standalone `dadl-dependencies` crate only; DADL computed-field syntax, storage materialization, query pushdown remain follow-ups.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Computed field syntax in DADL/Application Model | Declaring computed nodes from `dadl.yaml` | Deferred follow-up | architect |
| Materialization/storage invalidation | Persisting recomputed values | Deferred; Data Engine computed policy remains v1 restriction | architect |
| Permissions/workflows/UI integration | Runtime use of computed values | Deferred follow-ups | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
