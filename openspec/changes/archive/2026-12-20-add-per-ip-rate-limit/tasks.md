# Tasks

## 1. Implementation

- [x] 1.1 Add per-IP rate limiter/buckets, key extraction, runtime flag/serve ConnectInfo and tests; verification: `cargo test -p dadl-runtime --test security_api` passes with test DB.

## 2. Documentation

- [x] 2.1 Update `docs/runtime.md`, `docs/roadmap.md` for per-IP rate limit/R-02; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
