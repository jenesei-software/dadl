# Tasks

## 1. Implementation

- [x] 1.1 Add StoragePort/Postgres maintenance lock + conformance test.
- [x] 1.2 Coordinate runtime startup/periodic audit pruning + docs/roadmap; verification: retention tests unchanged and docs match behavior.

## 2. Verification

- [x] 2.1 Run Rust fmt/clippy/workspace tests with PostgreSQL env, frontend tests/build/parity; verification: all pass.
- [x] 2.2 Run change-size/OpenSpec strict validation/sdd-state after verify.md/fingerprints; verification: all pass.
