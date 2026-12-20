# Tasks

## 1. Implementation

- [x] 1.1 Add TLS compose service, cert/start script, and env-gated verify-full/require integration test; verification: script `up` started healthy TLS PostgreSQL on localhost:55433 and `cargo test -p dadl-data-postgres --test postgres_pool_tls verify_full_tls...` passed with TLS env.

## 2. Documentation

- [x] 2.1 Update `docs/data-engine.md`, `docs/roadmap.md` for TLS test environment; verification: docs match script/test.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
