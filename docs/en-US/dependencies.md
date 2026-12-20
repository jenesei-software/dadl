---
navTitle: "Dependency engine"
---

# DADL Dependency Engine

Status: standalone dependency engine (`crates/dadl-dependencies`) implemented on top
of `dadl-expressions`. DADL computed-field syntax, storage materialization, and query
pushdown remain follow-ups.

The engine takes already compiled expressions (`CompiledExpression` from
`dadl-expressions`), builds a dependency graph from their `references()`, detects
cycles, computes deterministic evaluation order, evaluates all nodes, and incrementally
recomputes only affected nodes when external inputs change.

## Graph construction

Each definition is a `(node_name, CompiledExpression)` pair. A node name is the
expression-visible dotted path of the computed value (for example `issue.subtotal`).

- A referenced path that matches another node name is an **internal dependency**.
- Any other referenced path is an **external input** mapped to directly dependent
  nodes.
- Duplicate node names fail with `DependencyError::DuplicateNode`.
- Cycles (direct, indirect, or self-referential) fail with `DependencyError::Cycle`
  carrying a deterministic cycle path that ends with the repeated start node.
- `evaluation_order()` places every dependency before its dependents, breaking ties
  lexicographically.

Metadata accessors: `dependencies(node)`, `dependents(node)`, `external_inputs()`,
`evaluation_order()`, and `contains_node(node)`.

## Full evaluation

`graph.compute_all(&base_context)` evaluates nodes in topological order over an
`EvaluationContext`. After each node evaluates, its value is inserted into the
evaluation context at its dotted path inside nested `Object` values, so downstream
expressions can reference upstream computed fields as normal paths.

The returned `ComputationState` exposes:

- `value(node)` / `computed_values()` — cached computed values;
- `base_context()` — base external inputs.

If any node fails, `compute_all` returns
`DependencyError::Evaluation { node, error }` with the underlying `EvalError`.

## Incremental recomputation

```rust
let report = graph.recompute(
    &mut state,
    &[("issue.discount".to_string(), ExprValue::Integer(7))],
)?;
```

- Updates are `(external_input_path, ExprValue)` pairs.
- An update path matches an external input when the paths are equal or when the update
  is a dotted prefix (for example `issue` matches `issue.price` and `issue.quantity`).
- The engine validates all update paths first; unknown paths return
  `DependencyError::UnknownInput`.
- Affected nodes are the matched direct dependents plus their transitive dependents,
  returned/recomputed in deterministic topological order.
- Unaffected nodes keep cached values and are reported in
  `RecomputeReport.skipped`; recomputed nodes are reported in order in
  `RecomputeReport.recomputed`.
- Updates and newly computed values are prepared on clones and committed only on
  success. A validation or evaluation failure leaves the prior `ComputationState`
  (base context and computed values) unchanged.

## Errors

`DependencyError`:

- `DuplicateNode { node }`;
- `Cycle { cycle }`;
- `UnknownInput { input }`;
- `Evaluation { node, error }` where `error` is `dadl_expressions::EvalError`.

## Non-goals in this slice

- DADL computed-field syntax in `dadl.yaml`/Application Model.
- Storage materialization, caching, query pushdown, or invalidation of persisted data.
- Recompilation of expressions when definitions change (callers rebuild the graph).
- Concurrent/parallel evaluation or event-driven debouncing.
