# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-dependencies/**, docs/dependencies.md, docs/expressions.md, docs/data-engine.md, README.md

Planning fingerprint: `sha256:69d95a27eebbcf790cbc324939e69870e5ce853c07ae57e66cc81f02f77a83b9`

Implementation fingerprint: `sha256:6b21a43784484f678ee6b754a4a162b65a3f0c698f6d5a8f1d8c9c6931c68cbc`

## Acceptance criteria

- [x] Workspace includes `dadl-dependencies`; metadata lists it and tests pass - evidence: `cargo metadata --no-deps` lists `dadl-dependencies`; `cargo test -p dadl-dependencies` passed 9 integration tests; `cargo test --workspace` with PostgreSQL env passed 94 tests.
- [x] `DependencyGraph::build` derives internal/external dependencies and rejects duplicates - evidence: test `graph_classifies_dependencies_and_order_deterministically` verifies internal deps/dependents/external inputs; test `duplicate_node_is_rejected` asserts `DependencyError::DuplicateNode`.
- [x] Cycle detection rejects direct/indirect/self cycles with deterministic path - evidence: test `mutual_and_self_cycles_are_reported` asserts `Cycle { cycle: ["a","b","a"] }` and self `["a","a"]`.
- [x] `evaluation_order()` deterministic dependencies-before-dependents lexicographic tie-break - evidence: test asserts exact order `["issue.ratio","issue.subtotal","issue.total","issue.doubled"]` and identical order/deps/external inputs across repeated builds.
- [x] `compute_all` evaluates nested computed paths and reports node-scoped evaluation errors - evidence: test `compute_all_evaluates_nested_computed_paths` asserts subtotal/total/doubled/ratio values over nested `issue` object; test `compute_all_identifies_failing_node` asserts `Evaluation { node: "issue.ratio", error: DivisionByZero }`.
- [x] `recompute` updates only transitive dependents, supports prefix updates, reports skipped nodes, updates base context, rejects unknown inputs - evidence: tests `recompute_updates_only_transitive_dependents` (discount update -> total+doubled, ratio/subtotal skipped; price update -> all four in topo order), `prefix_update_invalidates_all_matching_inputs` (`issue` object update recomputes all and updates base fields), `unknown_input_preserves_state` (`UnknownInput`).
- [x] Failed recomputation leaves prior state/base context unchanged - evidence: test `failed_recompute_preserves_state` asserts `Evaluation { node: "issue.ratio", error: DivisionByZero }` and state equals snapshot.
- [x] Tests cover scenarios deterministically; existing workspace tests remain green - evidence: 9 new dependency tests plus all existing suites passed in `cargo test --workspace` (94 tests total).
- [x] `docs/dependencies.md`, README link, and expressions/data-engine status updated - evidence: new `docs/dependencies.md`; README links it; `docs/expressions.md` status mentions dependency engine; `docs/data-engine.md` §8/§9 updated.
- [x] SDD checks and workspace fmt/clippy/tests pass - evidence: commands in Checks section all exit 0.

## OpenSpec scenarios

### dadl-dependencies

- [x] Dependency graph construction / Internal and external dependencies are classified - evidence: test `graph_classifies_dependencies_and_order_deterministically` asserts `dependencies("issue.total") == {"issue.subtotal"}`, direct dependents of `issue.subtotal`/`issue.total`, and external inputs set `{issue.discount,issue.divisor,issue.price,issue.quantity}`.
- [x] Dependency graph construction / Duplicate node is rejected - evidence: test `duplicate_node_is_rejected` asserts `DuplicateNode { node: "node" }`.
- [x] Cycle detection / Mutual cycle is reported - evidence: test `mutual_and_self_cycles_are_reported` asserts `Cycle { cycle: ["a","b","a"] }`.
- [x] Cycle detection / Self-dependency is reported - evidence: same test asserts self-loop `Cycle { cycle: ["a","a"] }`.
- [x] Deterministic topological order / Dependencies precede dependents deterministically - evidence: test asserts exact order `issue.ratio, issue.subtotal, issue.total, issue.doubled` and equal repeated builds.
- [x] Full evaluation with nested computed paths / Computed values feed downstream nodes - evidence: test `compute_all_evaluates_nested_computed_paths` asserts subtotal `30`, total `25`, doubled `50`, ratio `5`, computed len 4, base context equal, repeated compute equal.
- [x] Full evaluation with nested computed paths / Evaluation error identifies node - evidence: test `compute_all_identifies_failing_node` asserts node `issue.ratio` and `DivisionByZero`.
- [x] Incremental invalidation and recomputation / Input change recomputes only transitive dependents - evidence: test `recompute_updates_only_transitive_dependents` asserts discount update recomputes `["issue.total","issue.doubled"]` and skips `["issue.ratio","issue.subtotal"]`, values `30/23/46`; price update recomputes all in topological order.
- [x] Incremental invalidation and recomputation / Prefix update invalidates all matching inputs - evidence: test `prefix_update_invalidates_all_matching_inputs` updates `issue` object to new values and asserts all four nodes recomputed and base/context values updated (subtotal 100, total 98, doubled 196, ratio 5).
- [x] Incremental invalidation and recomputation / Unknown input and evaluation failure preserve state - evidence: tests `unknown_input_preserves_state` and `failed_recompute_preserves_state` assert errors and `state == snapshot` unchanged.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test -p dadl-dependencies`: passed (9 integration tests)
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 94 tests total
- `cargo metadata --no-deps`: lists `dadl-dependencies`
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget (4 capabilities, 24 scenarios)`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None.

## Residual gaps

- None for this change. DADL computed-field syntax, storage materialization/query pushdown, and runtime integration remain follow-ups per `clarify.md` and `docs/dependencies.md`.
