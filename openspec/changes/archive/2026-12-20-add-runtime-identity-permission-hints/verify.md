# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/src/{access.rs,api.rs}, crates/dadl-runtime/tests/{record_field_permissions.rs,security_api.rs}, apps/web-runtime/src/{model.ts,api.ts,permissions.ts,App.tsx,TablePage.tsx,CardPage.tsx,FormPage.tsx,styles.css,App.test.tsx}, docs/{runtime.md,web-runtime.md,roadmap.md}

Planning fingerprint: `sha256:8335d5abebe3508245b0e398d7dfe05a9381582ad77a31f7c5489b18b4255e15`

Implementation fingerprint: `sha256:c8c3ad16fbd6793b6261afba36da59632469e9b849ded2897756de12ac3039ce`

## Acceptance criteria

- [x] `/api/auth/me` identity/hint endpoint with static role/action allowed+fields hints and unauth 200 behavior; permissionless models disabled - evidence: `auth_me_reports_static_role_hints` (admin delete allowed true, member delete false, unknown actor authenticated false/actions denied, read fields list) and `auth_me_reports_disabled_permissions` passed.
- [x] Web identity fetch/types/helper and top-bar role badge - evidence: web test asserts `Role: admin` after fake `/api/auth/me` response.
- [x] Action permission hints: denied actions disabled with title + visible summary, allowed actions enabled; unavailable identity unchanged - evidence: web test asserts New Issue/Open enabled, row Edit/Delete disabled with titles, card Edit/Delete disabled with summary, form Save Issue enabled; existing tests with 404 `/api/auth/me` remain passing.
- [x] Docs updated (`docs/runtime.md`, `docs/web-runtime.md`, `docs/roadmap.md`) - evidence: endpoint semantics, role/action hints, and X-03 completion documented.

## OpenSpec scenarios

### dadl-runtime-security

- [x] Runtime identity and permission hint endpoint / Identity reports role-based action hints - evidence: runtime identity tests passed.

### dadl-web-runtime

- [x] Web runtime role and action permission hints / Permissions show role badge, hints, and disabled actions - evidence: permission hints web test passed; fallback behavior preserved.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed on rerun (one unrelated `workflow_audit_is_transactional_and_paged_in_postgres` flake under parallel load passed alone and in full rerun)
- `pnpm --dir apps/web-runtime test` / `build`: 15 passed / passed
- `pnpm --dir apps/studio test` / `build`: 11 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed; `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- Hints are static role/action hints without per-record `where` condition preview; server remains enforcement boundary.

## Residual gaps

- Per-record condition hint preview remains optional future refinement.
