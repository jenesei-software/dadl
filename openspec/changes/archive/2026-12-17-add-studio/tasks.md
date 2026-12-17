# Tasks

## 1. Implementation

- [x] 1.1 Add runtime dev endpoints (`/api/dev/check`, `/api/dev/graph`, `/api/dev/eval`, `/api/dev/templates`) over `dadl-devtools` with request validation and structured errors; verification: `cargo test -p dadl-runtime --test dev_api` passes.
- [x] 1.2 Scaffold `apps/studio` React/TypeScript/Vite/Vitest app, API client/types, and root studio scripts; verification: `pnpm install` and `tsc`/build succeed.
- [x] 1.3 Implement Studio editor, template/file loading, debounced validation, diagnostics, inspector, SVG/list graph viewer, and expression debugger; verification: Studio component tests pass.
- [x] 1.4 Run Rust workspace tests with PostgreSQL, frontend web-runtime and Studio tests/builds, and CLI example checks; verification: all pass.

## 2. Documentation

- [x] 2.1 Create `docs/studio.md` with dev/static launch, dev API shapes, features, security warning, and limitations.
- [x] 2.2 Update `docs/runtime.md`, `docs/devtools.md`, `docs/data-engine.md`, and README (scripts/diagram/docs/status).

## 3. Verification

- [x] 3.1 Run quality gate: Rust fmt/clippy/tests, Studio test/build, web-runtime test/build; verification: all exit `0`.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, schema validation, OpenSpec strict validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
