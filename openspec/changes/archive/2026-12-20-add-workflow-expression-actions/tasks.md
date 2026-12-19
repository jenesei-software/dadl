# Tasks

## 1. Implementation

- [x] 1.1 Add model/analyzer parsing+validation, runtime evaluation, inspect output, and analyzer/runtime tests; verification: `cargo test -p dadl-analyzer -p dadl-runtime` passes.

## 2. Documentation

- [x] 2.1 Update `docs/language.md`, `docs/runtime.md`, `docs/roadmap.md`; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
