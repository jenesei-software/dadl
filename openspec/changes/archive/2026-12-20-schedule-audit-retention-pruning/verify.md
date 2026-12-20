# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/Cargo.toml, crates/dadl-runtime/src/{security,runtime,main}.rs, crates/dadl-runtime/tests/runtime_api.rs, docs/{runtime,roadmap}.md

Planning fingerprint: `sha256:dcb58bbf4852788780570044b5fc2fdb042d8b01531d84c7986b1c2337b9c35b`

Implementation fingerprint: `sha256:5d853e18a08f335a076e2796de2a95f5ef652c16a9be64ebb8c98372c4121e59`

## Acceptance criteria

- [x] `audit_retention_interval_seconds` option/CLI/env added (default 3600, 0 disables periodic) and tokio time feature enabled - evidence: security/main/runtime.rs/Cargo.toml changes; CLI flags documented.
- [x] Runtime spawns weak-ref background task running transactional `prune_workflow_audit` each interval, stops when runtime dropped and ignores per-tick errors - evidence: `prune_audit_once` helper + interval task in `Runtime::new`.
- [x] Test proves entry created after startup is periodically pruned without restart - evidence: `periodic_audit_retention_prunes_new_entries` (days=0, interval=1s) creates transition audit (total 1), periodic task removes it within deadline (total 0), passed in 1.12s.
- [x] Docs/roadmap updated - evidence: docs/runtime.md flag + behavior, docs/roadmap.md R-03 complete.

## OpenSpec scenarios

### dadl-workflow-audit

- [x] Periodic workflow audit retention / Periodic prune removes newly aged audit entries - evidence: runtime_api periodic pruning test passed.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test`: 10 passed; build passed
- `pnpm --dir apps/website test`: 13 passed (one parallel run failed under load, immediate rerun passed); build passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate schedule-audit-retention-pruning --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after archive

## Specification deviations

- None. Periodic task uses weak runtime state; multi-replica leader coordination for pruning is out of scope (deletes are idempotent/transactional).

## Residual gaps

- Multi-replica leader coordination/scheduling deduplication remains an optional deployment concern.
