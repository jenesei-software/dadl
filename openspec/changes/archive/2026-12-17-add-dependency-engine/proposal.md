## Goal

Implement the standalone Dependency Engine as a new Rust crate `dadl-dependencies`
built on `dadl-expressions`: dependency graph construction from compiled computed-field
expressions, cycle detection, deterministic topological evaluation order, full
evaluation with nested computed paths, and incremental invalidation/recomputation when
external inputs change.

## Context

The Expression Engine (`crates/dadl-expressions`) is implemented and exposes
`CompiledExpression::references()`. `docs/concept.md` Stage 5 requires dependency graph
building, cycle detection, evaluation ordering, invalidation of dependent values, and
incremental recomputation.

This change implements the pure Dependency Engine library. DADL computed-field syntax
in `dadl.yaml`/Application Model, storage materialization, query pushdown, and
permissions remain follow-ups.

## In scope / out of scope

### In scope

- New crate `crates/dadl-dependencies` (depends on `dadl-expressions`; no storage or
  runtime dependencies).
- `DependencyGraph::build` from `(node_name, CompiledExpression)` definitions:
  - node keys map to computed values referenced by expressions;
  - internal dependencies = referenced paths that are also node keys;
  - external inputs = referenced paths not defined as nodes;
  - duplicate node error.
- Deterministic cycle detection (including self-dependency) returning the cycle path.
- Deterministic topological evaluation order (dependencies before dependents,
  lexicographic tie-break).
- `compute_all(&base_context)` evaluates nodes in order, inserting each computed value
  into nested context paths so downstream expressions see it; returns
  `ComputationState`.
- `recompute(&state, &updates)` accepts external input path updates, computes
  transitive affected nodes via prefix/exact external input matching, recomputes only
  affected nodes in topological order, preserves unaffected cached values, updates the
  base context/state atomically, and reports `RecomputeReport { recomputed, skipped }`.
- Structured `DependencyError`: duplicate node, cycle, unknown input, evaluation error
  with node context; failed recomputation leaves state unchanged.
- Tests covering DAG/order, cycles/self-loop, nested computed paths, incremental
  invalidation and no-op unaffected nodes, update errors, duplicate nodes, evaluation
  errors, determinism.
- Documentation `docs/dependencies.md`, README link, and `docs/expressions.md` /
  `docs/data-engine.md` status updates.

### Out of scope

- DADL computed-field syntax in `dadl.yaml`/Application Model.
- Storage materialization/caching/query pushdown in `dadl-data`/PostgreSQL adapter.
- Permissions, workflows, HTTP API, UI Runtime.
- Expression recompilation on schema change (nodes are built from already compiled
  expressions; callers rebuild graph when definitions change).
- Concurrent/parallel evaluation or partial dirty-state persistence.
- Time-based debounce/throttling or event streams.

## Acceptance criteria

- [ ] Workspace includes `dadl-dependencies`; metadata lists it and tests pass.
- [ ] `DependencyGraph::build` derives internal/external dependencies from compiled expression references and rejects duplicate node names.
- [ ] Cycle detection rejects direct/indirect/self cycles with a deterministic cycle path.
- [ ] `evaluation_order()` is deterministic (dependencies before dependents, lexicographic tie-break).
- [ ] `compute_all` evaluates nodes over an `EvaluationContext`, writes nested computed paths (e.g. `issue.subtotal`), and returns correct values; evaluation failures include the node name.
- [ ] `recompute` with external input updates recomputes exactly transitive dependents in topological order, leaves unaffected nodes unchanged/skipped, updates nested base inputs, supports path-prefix updates, and returns `UnknownInput` for unknown/unchanged inputs.
- [ ] Failed recomputation (evaluation error) leaves prior `ComputationState` values and base context unchanged.
- [ ] Tests cover all scenarios deterministically; existing workspace tests remain green.
- [ ] `docs/dependencies.md` documents graph/order/incremental semantics; README links it; `docs/expressions.md`/`docs/data-engine.md` reflect Dependency Engine status and deferred materialization.
- [ ] SDD checks and workspace fmt/clippy/tests pass.

## Capabilities

### New Capabilities

- `dadl-dependencies`: Dependency graph construction, cycle detection, deterministic
  topological order, full evaluation with nested computed values, and incremental
  invalidation/recomputation.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- A computed node name is the expression-visible path of its value (e.g.
  `issue.subtotal`), matching `CompiledExpression::references()` paths; node names are
  dotted paths inserted into nested `Object` context values.
- Expressions are compiled against a `TypeEnvironment` that includes both base fields
  and computed field types; `dadl-expressions` is unchanged by this change.
- External input updates are accepted as `(path, ExprValue)` pairs; path prefixes
  invalidate all external references beneath them.
