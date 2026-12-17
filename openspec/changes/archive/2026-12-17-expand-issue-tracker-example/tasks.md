# Tasks

## 1. Implementation

- [x] 1.1 Expand `examples/issue-tracker/dadl.yaml` with project/comment entities, issue fields/computed, permissions, and views/pages; mirror in `dadl.json`; verification: YAML/JSON checks and canonical parity pass.
- [x] 1.2 Update `templates/issue-tracker/dadl.yaml` from example and remove extra template JSON artifact; verification: `dadl init --template issue-tracker` validates as 5 entities.
- [x] 1.3 Update CLI/PG runtime tests expectations and added-field collision; verification: `cargo test --workspace` with PostgreSQL passes.
- [x] 1.4 Run full Rust/frontend/CLI regression checks; verification: all pass.

## 2. Documentation

- [x] 2.1 Update `docs/runtime.md`, `docs/web-runtime.md`, `docs/studio.md`, and `docs/devtools.md` for expanded Issue Tracker entities/fields/views/example counts.

## 3. Verification

- [x] 3.1 Run quality gate: fmt/clippy/cargo tests with PostgreSQL, CLI example checks/inspect, frontend tests; verification: all exit `0`.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, schema validation, OpenSpec strict validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
