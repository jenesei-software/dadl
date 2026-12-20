# Tasks

## 1. Implementation

- [x] 1.1 Add PostgreSQL targeted materialized input loader and switch targeted refresh; verification: existing materialized Postgres test passes.
- [x] 1.2 Add nested-chain Postgres conformance test; update docs/data-engine.md and docs/roadmap.md; verification: tests/docs pass.

## 2. Verification

- [x] 2.1 Run Rust fmt/clippy/workspace tests with PostgreSQL env, frontend tests/build/parity; verification: all pass.
- [x] 2.2 Run change-size/OpenSpec strict validation/sdd-state after verify.md/fingerprints; verification: all pass.
