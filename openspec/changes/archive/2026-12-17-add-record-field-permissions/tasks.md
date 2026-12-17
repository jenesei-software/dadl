# Tasks

## 1. Implementation

- [x] 1.1 Add `ActionPolicyModel` with legacy/detailed deserialization and update `EntityPolicyModel`; verification: model serde tests pass.
- [x] 1.2 Extend analyzer permissions validation with rule mappings, policy type environment, `where` Boolean validation, `fields` rules, and diagnostics/tests; verification: analyzer tests pass.
- [x] 1.3 Implement runtime record condition evaluation, list/query filtering/pagination, field masking, query field restrictions, and write field allowlist checks; verification: `record_field_permissions` test passes.
- [x] 1.4 Run full Rust/PostgreSQL/frontend/CLI regression checks; verification: all pass.

## 2. Documentation

- [x] 2.1 Update `docs/language.md` permissions rule syntax/environment/validation.
- [x] 2.2 Update `docs/runtime.md` record/field enforcement behavior and `docs/data-engine.md`/README status.

## 3. Verification

- [x] 3.1 Run quality gate: fmt/clippy/cargo tests with PostgreSQL and frontend tests; verification: all exit `0`.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, schema validation, OpenSpec strict validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
