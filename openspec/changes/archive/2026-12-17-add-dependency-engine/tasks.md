# Tasks

## 1. Implementation

- [x] 1.1 Add `crates/dadl-dependencies` to workspace with `dadl-expressions` dependency and implement `error.rs`, `state.rs` types (`DependencyError`, `ComputationState`, `RecomputeReport`); verification: `cargo check -p dadl-dependencies` succeeds.
- [x] 1.2 Implement `graph.rs` with `DependencyGraph::build`, internal/external dependency classification, duplicate rejection, deterministic Kahn topological order, deterministic cycle detection, and metadata/`affected_nodes`; verification: unit tests cover duplicate/cycles/order/classification.
- [x] 1.3 Implement `engine.rs` `compute_all` with nested context value insertion and node-scoped evaluation errors; verification: integration test evaluates chained nested computed paths and error node detection.
- [x] 1.4 Implement `recompute` with external input exact/prefix validation and updates, transitive dependent invalidation in topo order, skipped unaffected nodes, and atomic state replacement; verification: tests cover exact/prefix updates, skipped nodes, unknown input, and failed recompute preserving state.
- [x] 1.5 Add integration tests in `crates/dadl-dependencies/tests/dependencies.rs` covering all capability scenarios deterministically; verification: `cargo test -p dadl-dependencies` passes.

## 2. Documentation

- [x] 2.1 Create `docs/dependencies.md` documenting graph construction, cycle/topological semantics, nested computed paths, incremental recomputation/atomicity, and errors; verification: doc matches implemented API and tests.
- [x] 2.2 Add `docs/dependencies.md` link to `README.md` and update `docs/expressions.md`/`docs/data-engine.md` status for Dependency Engine vs deferred computed-field syntax/materialization; verification: docs mention implemented dependency engine and remaining follow-ups.

## 3. Verification

- [x] 3.1 Run code quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; verification: all exit `0`.
- [x] 3.2 Run crate tests and metadata check: `cargo test -p dadl-dependencies`; `cargo metadata --no-deps` lists `dadl-dependencies`; verification: all pass/listed.
- [x] 3.3 Run SDD checks: `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
