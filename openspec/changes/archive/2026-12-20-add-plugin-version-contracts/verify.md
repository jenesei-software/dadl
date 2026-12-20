# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-kernel/**, crates/dadl-standard-plugins/**, crates/dadl-plugin-site/**, crates/dadl-plugin-docs/**, crates/dadl-plugin-wordmark/**, crates/dadl-plugin-wasm/**, crates/dadl-devtools/**, crates/dadl-cli/**, docs/backlog.json, docs/en-US/roadmap.md, docs/ru-RU/roadmap.md, docs/en-US/plugins.md, docs/en-US/plugin-authoring.md, docs/ru-RU/plugins.md, docs/ru-RU/plugin-authoring.md

Planning fingerprint: `sha256:56cbcdd3d1b198405a016104ae18c06616910cb1284310cbbbdb3b78de0f4e55`

Implementation fingerprint: `sha256:985a43ff61a5de56756ea4457da60492d491c1e78afc0935adf5db81de0b66dc`

## Acceptance criteria

- [x] Platform/kernel/manifest-schema/ABI constants are single-sourced; standard plugins and scaffold use platform version and platform/ABI requirement helpers - evidence: `PLATFORM_VERSION`/`KERNEL_VERSION` from `env!("CARGO_PKG_VERSION")`, `MANIFEST_SCHEMA_VERSION=1`, `HOST_ABI_VERSION=1.0.0` + helpers in `dadl-kernel`; standard plugins use `PluginManifest::standard`, site/docs/wordmark manifests use platform helpers/versioned dependencies; scaffold test asserts emitted `version`/`dadl`/`manifest_version`/`abi`.
- [x] Manifests declare and validate `manifest_version` and `abi`; invalid schema or ABI-incompatible manifests fail registration/external load with diagnostics - evidence: kernel registration tests reject schema 2/abi ^2.0; `external::tests::rejects_missing_or_invalid_contract_and_dependency_fields` asserts missing/invalid paths; `plugins_cli` external fixture updated with explicit fields and passes.
- [x] `includes`/`requires` support optional semver constraints (`{id, version}` or legacy string id); invalid constraints fail and transitive conflicts produce path-scoped `DADL_INVALID_PLUGIN` diagnostics - evidence: `PluginDependency` custom serde; `resolves_versioned_dependency_constraints_and_rejects_conflicts` and `rejects_dependency_cycles_and_invalid_registration` pass; external dependency requirement validation tested.
- [x] Plugin metadata/scaffold lock/resolution behavior remains deterministic and existing models continue resolving - evidence: `cargo test --workspace` passes; `plugins_cli` model lock hash/external tests pass; standard preset resolution deterministic.
- [x] Documentation and backlog status (P-09) updated - evidence: both locale `plugins.md`/`plugin-authoring.md` updated; `docs/backlog.json` P-09 status `done` and `node scripts/backlog.mjs check` passes with regenerated roadmap pages.

## OpenSpec scenarios

### dadl-plugin-kernel

- [x] Plugin manifests and declarations / Valid plugin declarations - evidence: kernel/standard/CLI tests pass for string and `{id, version, config}` declarations.
- [x] Plugin manifests and declarations / Unknown or invalid plugin declarations - evidence: `reports_invalid_unknown_duplicate_and_version_diagnostics` passes; registration rejects invalid schema/ABI/dependency requirement.
- [x] Plugin manifests and declarations / Manifest schema and host ABI validated - evidence: `rejects_dependency_cycles_and_invalid_registration` and external contract tests assert `DADL_INVALID_PLUGIN` schema/ABI failures.
- [x] Preset, dependency ordering, and lock metadata / Preset expands deterministically - evidence: `resolves_preset_dependencies_and_stable_lock`, `preset_resolves_deterministically_to_standard_ids` pass.
- [x] Preset, dependency ordering, and lock metadata / Unknown dependency or cycle rejected - evidence: existing cycle/unknown tests pass.
- [x] Preset, dependency ordering, and lock metadata / Versioned dependency constraints resolved - evidence: `resolves_versioned_dependency_constraints_and_rejects_conflicts` passes valid transitive constraint and rejects `^0.2` vs `0.1.0`.
- [x] External plugin manifests, permissions, and integrity / External plugin package loads and resolves - evidence: external manifest loading/resolution tests and `plugins_cli` external test pass.
- [x] External plugin manifests, permissions, and integrity / Invalid or tampered external package rejected - evidence: existing tamper/invalid package tests pass.
- [x] External plugin manifests, permissions, and integrity / External manifest contract fields validated - evidence: `rejects_missing_or_invalid_contract_and_dependency_fields` passes.

### dadl-devtools

- [x] Plugin scaffolding and authoring commands / Scaffold initializes a working external plugin - evidence: devtools/CLI scaffold tests pass.
- [x] Plugin scaffolding and authoring commands / Scaffold plugin validates and renders through CLI - evidence: `devtools_cli` plugin scaffold test passes.
- [x] Plugin scaffolding and authoring commands / Plugin build refreshes artifact and integrity - evidence: existing scaffold build test passes.
- [x] Plugin scaffolding and authoring commands / Scaffold errors preserve safety - evidence: existing overwrite/missing-input tests pass.
- [x] Plugin scaffolding and authoring commands / Scaffold manifest uses platform version contracts - evidence: `scaffold_files_have_matching_integrity_and_metadata` asserts `version==PLATFORM_VERSION`, `dadl==platform_requirement()`, `manifest_version==1`, `abi==host_abi_requirement()`.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `node scripts/backlog.mjs check` / `node --test scripts/backlog.test.mjs`: passed (31 items, 3 tests)
- `pnpm --dir apps/website test` / `pnpm website:parity`: 26 passed / 4 passed
- `node scripts/sdd-state.mjs check` / `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed (41/41)

## Specification deviations

- None.

## Residual gaps

- Lockfile persistence/frozen verification/runtime lock checks remain in follow-up `add-plugin-lockfile`.
- Multi-version plugin selection (multiple manifests for one id) remains out of scope; constraints validate against the single active manifest and report conflicts.
