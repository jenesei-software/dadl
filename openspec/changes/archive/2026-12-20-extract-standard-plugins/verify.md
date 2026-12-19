# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-standard-plugins/**, crates/dadl-kernel/**, crates/dadl-analyzer/Cargo.toml, crates/dadl-analyzer/src/lib.rs, crates/dadl-cli/Cargo.toml, crates/dadl-cli/src/main.rs, docs/plugins.md, docs/roadmap.md, README.md

Planning fingerprint: `sha256:2a8802d8f0918ad6abe702372656010256db792be99625d7d49895a51a593799`

Implementation fingerprint: `sha256:4a23b1cbb60da1cbc040b981b104bba010b9c0568821cf56f96996e6df2c1101`

## Acceptance criteria

- [x] `dadl-kernel` contains no standard plugin ids/descriptors and resolves only explicitly registered manifests - evidence: kernel `standard()` and standard manifest literals removed; `rg "@dadl/" crates/dadl-kernel` returns no matches; kernel tests use `test_registry()` custom manifests and assert `PluginRegistry::new()` is empty/unknown for models.
- [x] `dadl-standard-plugins` provides standard manifests and `@dadl/preset-app` with deterministic resolution/lock hash; analyzer/CLI use it and existing behavior/tests remain intact - evidence: new crate modules `data_core/permissions/workflows/views/presets`, `standard_manifests()`, `standard_registry()`; analyzer `check_document` and CLI `run_plugins` call `dadl_standard_plugins::standard_registry()`; CLI lock hash unchanged (`sha256:a3d1...`) and all existing tests pass.
- [x] Kernel tests cover custom-manifest resolution/locking/cycles/errors; standard package tests cover standard registry and empty-kernel rejection - evidence: `dadl-kernel` 6 tests pass; `dadl-standard-plugins` 3 tests pass (`standard_registry_provides_manifests_and_preset`, `preset_resolves_deterministically_to_standard_ids`, `empty_kernel_rejects_standard_preset`).
- [x] Docs/roadmap updated; fmt/clippy/workspace tests (PostgreSQL), website test/build, and SDD/OpenSpec checks pass - evidence: docs updated; fmt/clippy pass; workspace tests pass with PostgreSQL env; website 10 tests + build pass.

## OpenSpec scenarios

### dadl-plugin-kernel

- [x] Preset, dependency ordering, and lock metadata / Preset expands deterministically - evidence: kernel custom preset test asserts ordered ids/stability; standard package preset test asserts `STANDARD_APP_PLUGIN_IDS` order/lock determinism.
- [x] Preset, dependency ordering, and lock metadata / Unknown dependency or cycle rejected - evidence: kernel `rejects_dependency_cycles_and_invalid_registration` passes; empty kernel unknown test passes.

### dadl-standard-plugins

- [x] Standard plugin package manifests and preset / Standard registry preserves application behavior - evidence: analyzer 37 tests and CLI `plugins_cli` 3 tests pass; CLI plugin lock hash matches previous standard resolution; examples `dadl check` OK.
- [x] Standard plugin package manifests and preset / Bare kernel has no standard plugins - evidence: `empty_kernel_rejects_standard_preset` test asserts `DADL_UNKNOWN_PLUGIN` at `plugins.0` for `@dadl/preset-app` against empty kernel.
- [x] Standard plugin package manifests and preset / Custom registry resolution works - evidence: kernel custom manifest tests resolve `test/preset`, version/config lock, malformed/unknown/duplicate/version diagnostics, cycles; analyzer `check_document_with_registry` remains available.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `cargo run -q -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --format json`: valid true, 5 resolved plugins, lock hash `sha256:a3d1bd20...`
- `cargo run -q -p dadl-cli -- check examples/issue-tracker/dadl.yaml`: `OK: issue-tracker (5 entities)`
- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate extract-standard-plugins --type change --strict --no-interactive`: valid
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after marking tasks complete with matching fingerprints

## Specification deviations

- None for this scoped slice: standard manifests/preset/package ownership extracted; existing feature analyzer/runtime implementation files remain in core crates and will be moved incrementally behind the extracted manifests as documented in `clarify.md`/`docs/plugins.md`.

## Residual gaps

- Analyzer/runtime feature implementations (validators/endpoints) still live in core crates; site/HTML/docs/wordmark plugins and `preset-site` are next roadmap steps.
