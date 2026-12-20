# Tasks

## 1. Implementation

- [x] 1.1 Add TLS termination config/listener/serve wiring and TLS runtime test; verification: HTTPS request succeeds and invalid config fails.
- [x] 1.2 Add shared rate-limit storage port/Postgres implementation/middleware + tests; verification: Postgres bucket and two-runtime shared limiter tests pass.

## 2. Documentation

- [x] 2.1 Update `docs/runtime.md`, `docs/roadmap.md`; verification: docs match flags/behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md/fingerprints; verification: all pass.
