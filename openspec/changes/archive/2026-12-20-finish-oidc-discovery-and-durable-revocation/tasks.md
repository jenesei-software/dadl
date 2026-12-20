# Tasks

## 1. Implementation

- [x] 1.1 Implement remote OIDC discovery/JWKS fetch/caching/config with tests; verification: discovery cache test passes and malformed URL startup fails.
- [x] 1.2 Implement storage-backed durable revocation (port/memory/Postgres/runtime) with restart/reconnect tests; verification: workspace and PostgreSQL tests pass.

## 2. Documentation

- [x] 2.1 Update `docs/runtime.md`, `docs/roadmap.md`; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md/fingerprints; verification: all pass.
