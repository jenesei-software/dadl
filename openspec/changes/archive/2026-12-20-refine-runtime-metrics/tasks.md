# Tasks

## 1. Implementation

- [x] 1.1 Add PoolStats/port method/Postgres override and extended metrics/instrumentation with test; verification: metrics test asserts labeled operation counters and pool gauges.
- [x] 2.1 Update `docs/runtime.md`, `docs/roadmap.md`; verification: docs match metrics output.

## 2. Verification

- [x] 2.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests/build; verification: all pass.
- [x] 2.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md/fingerprints; verification: all pass.
