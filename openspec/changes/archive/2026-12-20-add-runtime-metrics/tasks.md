# Tasks

## 1. Implementation

- [x] 1.1 Add runtime metrics collector, `/metrics` endpoint, middleware/rate-limit accounting and tests; verification: `cargo test -p dadl-runtime` passes with test DB.

## 2. Documentation

- [x] 2.1 Update `docs/runtime.md` and `docs/roadmap.md` for metrics/R-05; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
