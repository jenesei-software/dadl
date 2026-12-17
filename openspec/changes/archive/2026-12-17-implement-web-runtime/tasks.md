# Tasks

## 1. Implementation

- [x] 1.1 Set up pnpm workspace and `apps/web-runtime` React/TypeScript/Vite/Vitest scaffold (`package.json`, tsconfig, vite config, index.html, styles); verification: `pnpm install` and initial build succeed.
- [x] 1.2 Implement model types, API client with actor header/error parsing, condition evaluator, and App shell/navigation/actor/loading/empty states; verification: shell/actor tests pass.
- [x] 1.3 Implement table page filters/pagination/conditions/actions; card page fields/conditions/actions; form page typed inputs/reference options/draft conditions/create/update/errors/navigation; verification: Vitest component tests pass.
- [x] 1.4 Add `dadl-runtime --web-dir` static hosting (`web.rs`, `Runtime::router_with_web_dir`, CLI flag/validation) and Rust hosting tests; verification: `cargo test -p dadl-runtime` passes.
- [x] 1.5 Run frontend tests/build and workspace Rust tests with PostgreSQL env; verification: all checks pass.

## 2. Documentation

- [x] 2.1 Create `docs/web-runtime.md` with dev/build/static hosting/actor setup/Issue Tracker walkthrough/behavior/limitations.
- [x] 2.2 Update README (link/usage/diagram/status), `docs/runtime.md` (`--web-dir`/UI link), and `docs/data-engine.md` §9 status.

## 3. Verification

- [x] 3.1 Run quality gate: Rust fmt/clippy/tests with PostgreSQL, frontend `pnpm test` + `pnpm build`, CLI example checks; verification: all exit `0`.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, schema validation, OpenSpec strict validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
