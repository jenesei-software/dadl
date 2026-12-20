# Tasks

## 1. Implementation

- [x] 1.1 Add token claims/refresh/revocation + OIDC/JWKS verifier and runtime/CLI config with backend tests; verification: `cargo test -p dadl-runtime --test security_api` passes.
- [x] 1.2 Add web runtime refresh/sign-out UX with Vitest tests; verification: `pnpm --dir apps/web-runtime test` passes.

## 2. Documentation

- [x] 2.1 Update `docs/runtime.md`, `docs/web-runtime.md`, `docs/roadmap.md`; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md/fingerprints; verification: all pass.
