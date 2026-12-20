# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-data/src/{port,memory}.rs, crates/dadl-data-postgres/src/storage.rs, crates/dadl-runtime/src/{security,runtime,main}.rs, tests, apps/web-runtime/src/{api.ts,model.ts,CardPage.tsx,App.test.tsx}, docs/{runtime,web-runtime,roadmap}.md

Planning fingerprint: `sha256:44d89b4d583fe73700bdbb1c9c2d65636108013e4e219f0ecacd12f076b70488`

Implementation fingerprint: `sha256:ea947a8fb020019cb594042420bd00a4625bd67cc09e7fbe729cc94bd6c21570`

## Acceptance criteria

- [x] Storage port pruning (memory + PostgreSQL) removes old audit entries by cutoff and leaves recent entries readable - evidence: `memory_audit_retention_prunes_by_cutoff` and `postgres_audit_retention_prunes_by_cutoff` (3650 days removes 0, 0 days removes 1 and history total becomes 0).
- [x] Runtime CLI/env `audit_retention_days` prunes transactionally on startup - evidence: `startup_audit_retention_prunes_old_history` starts runtime with day 0 and history API returns total 0; runtime begin/prune/commit/rollback logic.
- [x] Web runtime card History panel and authenticated CSV export - evidence: `shows record workflow history and exports authenticated CSV` asserts history request header/body rendering and `?format=csv` authenticated fetch.

## OpenSpec scenarios

### dadl-workflow-audit

- [x] Workflow audit retention pruning / Prune removes old entries without touching recent ones - evidence: memory + PostgreSQL retention tests.
- [x] Workflow audit retention pruning / Startup retention configuration prunes transactionally - evidence: runtime startup retention test with day 0 prune.

### dadl-web-runtime

- [x] Record history UI and CSV download / Card page shows transition history - evidence: Vitest history panel assertions.
- [x] Record history UI and CSV download / Export CSV downloads authenticated payload - evidence: Vitest export call with actor header and format=csv; successful blob path covered in component code.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test`: 9 passed; build passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-workflow-audit-retention-history-ui --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after archive

## Specification deviations

- None. Periodic scheduling is left to external scheduler; startup prune and storage API are implemented.

## Residual gaps

- In-process scheduled/periodic audit pruning remains optional.
