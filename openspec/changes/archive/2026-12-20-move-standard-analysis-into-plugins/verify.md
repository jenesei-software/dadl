# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-analyzer-support/**, crates/dadl-kernel/src/lib.rs, crates/dadl-standard-plugins/Cargo.toml, crates/dadl-standard-plugins/src/**, crates/dadl-analyzer/Cargo.toml, crates/dadl-analyzer/src/lib.rs, examples/invalid/*.yaml, docs/plugins.md, docs/roadmap.md

Planning fingerprint: `sha256:5ad3d5f2bfd3ad3dc01db53abf84e43a99a83e00df6ff0fad43e45646f79d9fe`

Implementation fingerprint: `sha256:60c8756f4ee362e2f7cee62a23a0dabc33b5153efe2f495f5d5211736db9a136`

## Acceptance criteria

- [x] New `dadl-analyzer-support` crate provides shared AnalysisContext helpers and computed/type/date helpers; analyzer and standard plugins depend on it without cycles - evidence: workspace builds; support crate tests compile; analyzer tests 42 pass.
- [x] Kernel Plugin hooks compile_section/SectionContribution and validate_model implemented; standard registry registers actual plugin structs - evidence: standard_plugins tests 3 pass; analyzer standard model diagnostics/model normalization preserved (all 41 existing analyzer tests pass plus new disabled-hook test).
- [x] Standard section analysis moved into `dadl-standard-plugins/src/sections.rs`; disabled capability validators no longer run; invalid semantic fixtures declare preset-app - evidence: analyzer test `kernel_disabled_standard_capability_does_not_run_section_validators` passes; CLI fixture tests pass.
- [x] Docs/roadmap updated - evidence: docs/plugins.md and docs/roadmap.md P-03 reflect analysis extraction.

## OpenSpec scenarios

### dadl-plugin-kernel

- [x] Model section compilation and validation hooks / Enabled plugin owns section normalization - evidence: standard analyzer tests + existing invalid fixtures now pass with preset plugin hooks.
- [x] Model section compilation and validation hooks / Disabled capability is not validated - evidence: new analyzer test asserts only DADL_MISSING_CAPABILITY and no DADL_INVALID_FIELD_TYPE.

### dadl-standard-plugins

- [x] Standard plugin feature analysis ownership / Standard plugins preserve application model normalization - evidence: 41 analyzer tests pass unchanged diagnostics/normalized model assertions.
- [x] Standard plugin feature analysis ownership / Plugin hook error propagation - evidence: existing diagnostics tests for entities/permissions/workflows/views/computed all pass.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (PostgreSQL container restarted fresh)
- `pnpm --dir apps/web-runtime test`: 10 passed; build passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate move-standard-analysis-into-plugins --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after archive

## Specification deviations

- None. Standard section validation code lives in the standard plugin crate using extension trait methods over shared AnalysisContext; analyzer orchestrates hooks only. Invalid semantic example fixtures now explicitly enable `@dadl/preset-app` (consistent with plugin-first gating).

## Residual gaps

- Runtime/storage/HTTP plugin catalog and runtime capability gating remain a follow-up change.
