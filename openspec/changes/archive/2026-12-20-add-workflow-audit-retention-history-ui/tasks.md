# Tasks

## 1. Implementation

- [x] 1.1 Add storage audit pruning + runtime/CLI retention option with tests; verification: memory/PostgreSQL prune tests and runtime startup prune test pass.
- [x] 1.2 Add web runtime history API/UI/CSV export with tests; verification: `pnpm --dir apps/web-runtime test` passes.

## 2. Documentation

- [x] 2.1 Update `docs/runtime.md`, `docs/web-runtime.md`, `docs/roadmap.md`; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md/fingerprints; verification: all pass.
