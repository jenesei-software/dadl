# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-kernel/**, crates/dadl-analyzer/**, crates/dadl-cli/**, crates/dadl-runtime/tests/**, examples/**, templates/**, docs/plugins.md, docs/language.md, docs/devtools.md, docs/roadmap.md, README.md

Planning fingerprint: `sha256:14be1d682f54d0a41639477b9403a07a8266be4d5432e10d48431342f0bad65a`

Implementation fingerprint: `sha256:1e25b1699a5f06e19c1c2e0525f616a61e9e84abcc23d8eb049d0537d2459cdb`

## Acceptance criteria

- [x] Kernel resolves `plugins` declarations (strings/mappings), preset includes, dependencies, version requirements, deterministic lock hash; unknown/malformed/duplicate/cyclic/version-incompatible diagnostics - evidence: `dadl-kernel` 5 tests cover standard registry, preset ordering/lock determinism, mapping version/config canonical lock, malformed/unknown/duplicate/version diagnostics, dependency cycle/invalid registration; `dadl plugins` CLI tests pass.
- [x] Bare envelope valid; missing capability sections fail `DADL_MISSING_CAPABILITY` naming plugins; data-core alone enables `entities` but not `permissions`; preset preserves standard models - evidence: analyzer kernel tests `kernel_bare_envelope_and_missing_capability_diagnostics`, `kernel_explicit_plugin_gates_only_its_capability`, `kernel_preset_keeps_standard_models_valid_and_reports_locks`, `kernel_reports_unknown_and_invalid_plugin_declarations` pass; full analyzer suite 37 passed.
- [x] `dadl plugins` lists manifests and resolves/locks a model with human/JSON and error handling - evidence: `plugins_cli` 3 tests pass; manual `dadl plugins --model examples/issue-tracker/dadl.yaml --format json` returned `valid:true` with 5 resolved plugins and `lock_hash: sha256:a3d1...`; `dadl check examples/issue-tracker/dadl.yaml` prints `OK: issue-tracker (5 entities)`.
- [x] Examples/templates declare plugins; all Rust/CLI/runtime/PostgreSQL tests, fmt/clippy, website docs build/test, and OpenSpec/SDD checks pass; docs updated - evidence: examples/templates/inline models migrated with `@dadl/preset-app`; workspace tests passed with PostgreSQL env; fmt/clippy passed; website 10 tests + build passed; docs updated.

## OpenSpec scenarios

### dadl-plugin-kernel

- [x] Plugin manifests and declarations / Valid plugin declarations - evidence: kernel tests `resolves_preset_dependencies_and_stable_lock`, `resolves_mapping_entries_with_version_and_config`; analyzer preset/explicit tests.
- [x] Plugin manifests and declarations / Unknown or invalid plugin declarations - evidence: kernel `reports_invalid_unknown_duplicate_and_version_diagnostics`; analyzer `kernel_reports_unknown_and_invalid_plugin_declarations`; CLI unknown-plugin failure test.
- [x] Preset, dependency ordering, and lock metadata / Preset expands deterministically - evidence: kernel test asserts ordered 5-plugin resolution and repeated stable hash; CLI repeat JSON output equality.
- [x] Preset, dependency ordering, and lock metadata / Unknown dependency or cycle rejected - evidence: kernel `rejects_dependency_cycles_and_invalid_registration` asserts cycle diagnostic and invalid version/kernel manifests.
- [x] Capability-gated model sections / Bare kernel rejects feature sections - evidence: analyzer test checks bare envelope valid and entities without plugins -> `DADL_MISSING_CAPABILITY` at `entities` naming data-core/preset.
- [x] Capability-gated model sections / Explicit plugin enables only its capability - evidence: analyzer test with only data-core accepts entities (no missing entities diagnostic) and fails `permissions` with missing capability.
- [x] Capability-gated model sections / Preset preserves standard app validation - evidence: analyzer preset test passes standard model; migrated examples/templates and full workspace tests pass.
- [x] Plugin metadata CLI / List plugins and resolve model lock - evidence: `plugins_cli` asserts human/JSON registry list, model resolution order, deterministic lock hash, and unknown-plugin exit 1/diagnostics.

### dadl-language

- [x] Document root and versioning / Valid minimal document - evidence: analyzer bare-envelope test valid with empty entities; preset standard test valid; examples pass CLI check.
- [x] Document root and versioning / Invalid root structure - evidence: `rejects_invalid_root` passes; missing capability tests and unknown plugin tests cover new diagnostics.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (including dadl-kernel 5, analyzer 37, plugins_cli 3)
- `cargo run -q -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --format json`: valid true, 5 plugins, deterministic lock hash
- `cargo run -q -p dadl-cli -- check examples/issue-tracker/dadl.yaml`: OK
- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-plugin-kernel --type change --strict --no-interactive`: valid
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after marking tasks complete with matching fingerprints

## Specification deviations

- None. Standard plugins are in-repo kernel descriptors in this slice; implementation extraction/external loading remain follow-ups as documented in `docs/plugins.md`/`docs/roadmap.md`.

## Residual gaps

- Existing implementations are still compiled into analyzer/runtime crates behind capability descriptors; extracting them into separate plugin packages/modules (`extract-standard-plugins`), external JS/WASM loading, and site/HTML/docs/wordmark plugins remain next steps.
