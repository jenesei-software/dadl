# Tasks

## 1. Implementation

- [x] 1.1 Add Playwright config/dependency, fixture server, and browser spec (plus Vitest exclude for e2e); verification: `pnpm --dir apps/web-runtime e2e` passes against built SPA.

## 2. Documentation

- [x] 2.1 Update `docs/web-runtime.md`, `docs/roadmap.md`, `.gitignore`; verification: docs match E2E command/behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests/build, browser E2E; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md/fingerprints; verification: all pass.
