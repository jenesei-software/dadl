# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/src/api.rs, crates/dadl-runtime/tests/runtime_api.rs, docs/runtime.md, docs/roadmap.md

Planning fingerprint: `sha256:629281af66b362f11d67358db2dbddacceaa9955764f14526fddf7f04d7d0a7d`

Implementation fingerprint: `sha256:c254019d010a3eee39cf02b658d05bd2d6ba37f3eb8291097ee4e98d19ef7b21`

## Acceptance criteria

- [x] History endpoint supports `format=csv` returning CSV attachment with required header and RFC-4180 escaping while preserving permissions/pagination - evidence: `workflow_guards_and_audit_history` asserts content-type, attachment disposition, header, two rows with actor/role, and invalid `format=xml` returns 400.
- [x] Default JSON behavior and auth/policy checks unchanged - evidence: existing assertions in runtime_api test still pass; format defaults to json.
- [x] Docs/roadmap updated and checks pass - evidence: docs/runtime.md history section, docs/roadmap.md R-03; checks below.

## OpenSpec scenarios

### dadl-workflow-audit

- [x] Workflow audit CSV export / History exports CSV rows - evidence: runtime_api test `workflow_guards_and_audit_history` checks header, 2 transition rows, admin actor/role, order.
- [x] Workflow audit CSV export / Invalid format rejected and permissions enforced - evidence: same test checks `format=xml` -> 400 INVALID_QUERY; existing unauthorized/404 history assertions pass.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-workflow-audit-export --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None.

## Residual gaps

- Audit retention policy/cleanup and web runtime history UI remain follow-ups.
