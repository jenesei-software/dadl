# Tasks

## 1. Implementation

- [x] 1.1 Add devtools plugin scaffold/WAT build module with tests; verification: `cargo test -p dadl-devtools` passes.
- [x] 1.2 Add CLI `dadl plugin init`/`dadl plugin build` commands and end-to-end scaffold/check/build/rebuild tests; verification: `cargo test -p dadl-cli --test devtools_cli` passes.

## 2. Documentation

- [x] 2.1 Write `docs/plugin-authoring.md` and update `docs/plugins.md`, `docs/devtools.md`, `docs/roadmap.md`, `README.md`; verification: authoring guide + commands match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
