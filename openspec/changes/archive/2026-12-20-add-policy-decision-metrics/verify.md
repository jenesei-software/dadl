# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/src/{metrics.rs,access.rs}, crates/dadl-runtime/tests/security_api.rs, docs/{runtime.md,roadmap.md}

Planning fingerprint: `sha256:026524bedb07e9878fbf3753cf97a91c1062a88e7840fb0bf97935aec7d2b499`

Implementation fingerprint: `sha256:ac715ca1b28d4d621b887e6ea244a21a9ccda21d10167b69a5d51f72aef038f8`

## Acceptance criteria

- [x] `dadl_policy_decisions_total{entity,action,result}` metric added with deterministic sorted rendering and authorize instrumentation - evidence: code and `metrics_report_policy_decisions` test passing.
- [x] Allowed and denied permission authorization decisions counted - evidence: test performs admin allowed `GET /api/entities/issue` (allowed=1) and missing-actor denied request (denied=1) and asserts labeled counters; existing metrics tests still pass.
- [x] Docs updated (`docs/runtime.md`, `docs/roadmap.md`) - evidence: metric documented and R-05 marked complete.

## OpenSpec scenarios

### dadl-runtime-security

- [x] Policy decision metrics / Policy decisions increment allowed and denied counters - evidence: `metrics_report_policy_decisions` test passed.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test` / `build`: 13 passed / passed
- `pnpm --dir apps/studio test` / `build`: 6 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed; `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- Counters reflect runtime authorization decisions per entity/action; per-row storage query policy filtering is not counted per row.

## Residual gaps

None required for metrics roadmap scope.
