# Tasks

## 1. Implementation

- [x] 1.1 Add runtime `serve(runtime, bind, web_dir)` helper and root `compose.yaml`; verification: helper compiles and existing runtime tests pass.
- [x] 1.2 Implement `dadl dev` CLI subcommand with model/DB/UI/seed options, compose fallback, UI auto-build/hosting, storage-backed actor seeding, ready banner, and error handling; verification: `dadl dev --help` and CLI compile succeed.
- [x] 1.3 Add dev command tests (help/basic + Postgres-gated server/actor HTTP integration) and verify existing tests; verification: `cargo test -p dadl-cli` passes with env.
- [x] 1.4 Run full Rust/PostgreSQL/frontend/CLI regression checks; verification: all pass.

## 2. Documentation

- [x] 2.1 Update README quick start with one-command `dadl dev` flow, options, actor output, Docker/compose and build behavior.
- [x] 2.2 Update `docs/devtools.md`, `docs/web-runtime.md`, and `docs/studio.md` with `dadl dev` usage/quick-start notes.

## 3. Verification

- [x] 3.1 Run quality gate: fmt/clippy/cargo tests with PostgreSQL, dev command help/checks, frontend tests/builds; verification: all exit `0`.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, schema validation, OpenSpec strict validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
