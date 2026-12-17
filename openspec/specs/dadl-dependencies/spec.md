# dadl-dependencies Specification

## Purpose

Define the standalone Dependency Engine for DADL expressions: graph construction from
compiled expression references, cycle detection, deterministic topological ordering,
full evaluation, and incremental invalidation/recomputation.

## Requirements

### Requirement: Dependency graph construction

`DependencyGraph::build` SHALL accept unique `(node_name, CompiledExpression)` pairs.
For each node, referenced paths that are node names MUST become internal dependencies;
referenced paths that are not node names MUST become external inputs mapped to their
dependent nodes. Duplicate node names MUST fail with `DependencyError::DuplicateNode`.
Graph metadata accessors MUST expose node dependencies, dependents, external inputs,
and deterministic evaluation order.

#### Scenario: Internal and external dependencies are classified

- **WHEN** compiled expressions reference both computed node paths and base input paths
- **THEN** the graph records internal dependencies/dependents and external inputs separately

#### Scenario: Duplicate node is rejected

- **WHEN** two definitions use the same node name
- **THEN** graph construction fails with `DuplicateNode` naming the node

### Requirement: Cycle detection

The graph builder SHALL detect direct, indirect, and self-referential cycles and reject
graph construction with `DependencyError::Cycle { cycle }`. The cycle path MUST be
deterministic and include the repeated start node at the end.

#### Scenario: Mutual cycle is reported

- **WHEN** node `a` depends on `b` and `b` depends on `a`
- **THEN** build fails with `Cycle` whose cycle contains `a` and `b` in deterministic order

#### Scenario: Self-dependency is reported

- **WHEN** a node expression references its own node name
- **THEN** build fails with `Cycle` for `[node, node]`

### Requirement: Deterministic topological order

Evaluation order SHALL place every dependency before its dependents and break ties
lexicographically. Repeated builds of equivalent definitions MUST produce the same
order and the same graph metadata.

#### Scenario: Dependencies precede dependents deterministically

- **WHEN** a DAG contains branching and independent nodes
- **THEN** `evaluation_order()` lists dependencies before dependents and is identical across repeated builds

### Requirement: Full evaluation with nested computed paths

`compute_all(base_context)` SHALL evaluate nodes in topological order, insert each
computed value into the evaluation context at its dotted node path (including nested
`Object` paths such as `issue.subtotal`), and return a `ComputationState` exposing node
values and base context. Evaluation failures MUST return
`DependencyError::Evaluation { node, error }` identifying the failing node.

#### Scenario: Computed values feed downstream nodes

- **WHEN** a graph evaluates `issue.subtotal`, `issue.total`, and `issue.doubled` in dependency order over a base context
- **THEN** downstream expressions observe upstream computed values and the returned state exposes all computed values

#### Scenario: Evaluation error identifies node

- **WHEN** a node expression fails at runtime (for example division by zero)
- **THEN** `compute_all` returns `Evaluation` with that node name and the underlying `EvalError`

### Requirement: Incremental invalidation and recomputation

`recompute(state, updates)` SHALL apply external input path updates (exact path or path
prefix), validate each changed input against known external inputs, compute the
transitive dependent closure, and recompute only affected nodes in topological order
using updated base values. Unaffected nodes MUST retain cached values and appear in
`RecomputeReport.skipped`. Unknown inputs MUST return `UnknownInput`; evaluation/input
failures MUST leave the previous state values and base context unchanged.

#### Scenario: Input change recomputes only transitive dependents

- **WHEN** an external input affecting one branch of the graph is updated
- **THEN** exactly that node's transitive dependents are recomputed in topological order, others are skipped, and computed values update

#### Scenario: Prefix update invalidates all matching inputs

- **WHEN** an update uses a path prefix such as `issue`
- **THEN** all external inputs under that prefix are updated and their dependent nodes are recomputed

#### Scenario: Unknown input and evaluation failure preserve state

- **WHEN** `recompute` receives an unknown input path or an evaluation fails while recomputing
- **THEN** it returns `UnknownInput` or `Evaluation` respectively and the prior state/base context remain unchanged
