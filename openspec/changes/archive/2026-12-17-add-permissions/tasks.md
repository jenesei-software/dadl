# Tasks

## 1. Implementation

- [x] 1.1 Add permissions model DTOs (`PermissionsModel`, `EntityPolicyModel`, `PermissionAction`, `ApplicationModel.permissions`) and update workspace model constructors; verification: `cargo check --workspace` succeeds.
- [x] 1.2 Implement analyzer validation and normalization for root `permissions` with path-scoped `DADL_INVALID_PERMISSIONS` diagnostics; verification: analyzer valid/invalid tests pass.
- [x] 1.3 Implement runtime actor resolution and authorization in `access.rs`/`error.rs`/`api.rs` (header, role lookup, wildcard, 401/403, action mapping, open-model compatibility); verification: runtime permission tests pass.
- [x] 1.4 Add permissions block to Issue Tracker YAML/JSON and update/add in-memory and PostgreSQL runtime tests with seeded actors and denial/no-mutation coverage; verification: runtime and CLI tests pass.
## 2. Documentation

- [x] 2.1 Update `docs/language.md` with permissions syntax/validation/normalization and remove permissions from out-of-scope list.
- [x] 2.2 Update `docs/runtime.md` with actor header, role resolution, action mapping, 401/403 errors, bootstrap guidance, and example commands.
- [x] 2.3 Update `docs/data-engine.md` §9 and README status/diagram for implemented permissions and deferrals.

## 3. Verification

- [x] 3.1 Run quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with `DADL_TEST_DATABASE_URL`; verification: all exit `0`.
- [x] 3.2 Run analyzer/runtime/CLI example checks and `node scripts/check-change-size.mjs`; verification: all exit `0`.
- [x] 3.3 Run `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
