# Plan

## Approach

Add workspace crate `crates/dadl-dependencies` depending on `dadl-expressions`:

1. `error.rs` — `DependencyError` variants `DuplicateNode`, `Cycle`, `UnknownInput`,
   `Evaluation { node, error: EvalError }` with Display/Error.
2. `graph.rs` — `DependencyGraph::build` with node definitions, internal/external
   dependency classification, duplicate detection, deterministic cycle detection,
   Kahn topological order with lexicographic tie-break, metadata accessors
   (`dependencies`, `dependents`, `external_inputs`, `evaluation_order`), and
   `affected_nodes(changed_inputs)` validation/closure.
3. `state.rs` — `ComputationState` (`base` context + computed values) and
   `RecomputeReport { recomputed, skipped }`; nested context path insert/update helpers
   for dotted computed paths.
4. `engine.rs` — `compute_all(base_context)` and `recompute(state, updates)`:
   - compute_all evaluates in topological order, inserting computed values into nested
     context paths, wrapping evaluation errors with node name;
   - recompute validates/updates external inputs on a cloned base, computes affected
     transitive dependents via `affected_nodes`, evaluates only those in topological
     order, retains cached unaffected values, commits state atomically, returns report.
5. `lib.rs` — public exports.
6. Tests in `crates/dadl-dependencies/tests/dependencies.rs` covering graph
   classification, duplicate nodes, mutual/self cycles, deterministic topo order,
   nested computed value evaluation, evaluation errors, exact/prefix incremental
   recomputation, skipped nodes, unknown inputs, and atomic rollback on failure.
7. Docs: `docs/dependencies.md`; README link; `docs/expressions.md` and
   `docs/data-engine.md` status updates noting Dependency Engine implemented while DADL
   computed-field syntax/materialization remain follow-ups.

## Affected files and modules

- `Cargo.toml`: workspace member `crates/dadl-dependencies` and `dadl-dependencies`
  workspace dependency.
- `crates/dadl-dependencies/Cargo.toml`, `src/{lib,error,graph,state,engine}.rs`.
- `crates/dadl-dependencies/tests/dependencies.rs`.
- `docs/dependencies.md` (new), `README.md`, `docs/expressions.md`,
  `docs/data-engine.md`.

## Documentation impact

- `docs/dependencies.md` (new): graph construction, cycle/topological semantics,
  nested computed paths, incremental recomputation/atomicity, errors.
- `README.md`: link `docs/dependencies.md` under Documentation.
- `docs/expressions.md`: update status header for Dependency Engine implemented and
  deferred computed-field syntax/materialization.
- `docs/data-engine.md`: §8/§9 status note Dependency Engine implemented, DADL
  computed-field syntax/materialization still follow-ups.

## Decisions and alternatives

- **Dotted node keys = expression paths** -> aligns with `references()` and avoids a
  separate alias mapping; nested context insertion lets `issue.total` reference
  `issue.subtotal`.
- **Pure graph over compiled expressions** -> keeps dependency engine independent from
  parser/type environment; callers recompile/re-build when definitions change.
- **Kahn + lexicographic ready set** -> deterministic order and simple cycle detection;
  DFS extracts deterministic cycle path for diagnostics.
- **Atomic state replacement** -> updates/evaluation happen on clones and commit only
  on success, guaranteeing failed recomputation doesn't corrupt cached values.
- **External input exact/prefix invalidation** -> supports field-level and object-level
  updates (`issue.price`, `issue`).

## Compatibility, risks, and rollback

- **Risk: nested path insertion clobbers base fields** -> clone existing root Object
  and update only path segments; tests cover computing `issue.subtotal/total/doubled`
  over base `issue` fields.
- **Risk: nondeterministic topo order/cycles** -> BTreeMap/BTreeSet structures and
  deterministic DFS cycle extraction; tests compare repeated builds and cycle paths.
- **Risk: partial recompute on error** -> local cloned state/base; tests verify failed
  update leaves old values/context.
- **Rollback:** remove new crate member/docs; `dadl-expressions` API unchanged.

## Open assumptions

- References `clarify.md`: computed-field syntax, materialization/pushdown, and runtime
  integration remain follow-ups.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` (with `DADL_TEST_DATABASE_URL` for PostgreSQL suites)
- `cargo test -p dadl-dependencies`
- `cargo metadata --no-deps` lists `dadl-dependencies`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
