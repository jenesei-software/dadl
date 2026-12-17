# Tasks

## 1. Implementation

- [x] 1.1 Add views model DTOs and optional `ApplicationModel.views`; update workspace model constructors; verification: `cargo check --workspace` succeeds.
- [x] 1.2 Implement analyzer validation/normalization for `views` (pages, navigation, actions, filters, conditions) with `DADL_INVALID_VIEW` diagnostics and tests; verification: analyzer tests pass.
- [x] 1.3 Add Issue Tracker views to YAML/JSON and verify canonical parity/validity; verification: CLI checks/tests pass.

## 2. Documentation

- [x] 2.1 Update `docs/language.md` with views syntax/rules/normalized model bullets.
- [x] 2.2 Update `docs/runtime.md`, `docs/data-engine.md`, and README for declarative views/UI runtime status.

## 3. Verification

- [x] 3.1 Run quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with `DADL_TEST_DATABASE_URL`; verification: all exit `0`.
- [x] 3.2 Run analyzer/CLI checks and `node scripts/check-change-size.mjs`; verification: all exit `0`.
- [x] 3.3 Run schema/OpenSpec validation and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
