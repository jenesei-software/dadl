# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: .github/workflows/ci.yml, Cargo.lock, README.md, crates/dadl-cli/**, crates/dadl-kernel/**, crates/dadl-runtime/**, docs/backlog.json, docs/en-US/README.md, docs/en-US/devtools.md, docs/en-US/plugin-authoring.md, docs/en-US/plugins.md, docs/en-US/roadmap.md, docs/ru-RU/README.md, docs/ru-RU/devtools.md, docs/ru-RU/plugin-authoring.md, docs/ru-RU/plugins.md, docs/ru-RU/roadmap.md, examples/issue-tracker/dadl.lock, examples/website/dadl.lock

Planning fingerprint: `sha256:168304feb737a1ee81464fa1c4a3ec1203ba4d4cf81433fb504864001ad05776`

Implementation fingerprint: `sha256:a7ee6e26f0dbdff3ba8d67c4dfe35bbc1d297028e957a7e315f6dc8189acebc6`

## Acceptance criteria

- [x] `dadl.lock` JSON has `lock_version: 1`, platform/ABI/manifest-schema versions, deterministic `lock_hash`, and complete resolved plugin entries; lock hash changes when platform/ABI/dependency constraints/config/permissions/integrity change - evidence: kernel lockfile tests assert deterministic build/render/parse/validate entries; `lock_hash_from_lines` includes platform/ABI/schema and kernel lock lines include `dadl`/`abi`/`manifest_version`/`includes`/`requires`/config/permissions/integrity; example locks contain all fields.
- [x] `dadl plugins --model ... --write-lock` writes the lockfile (or `--lockfile` path); `--check-lock`/`--frozen` validates current lock and fails on missing, invalid, or stale/tampered lock with path-scoped diagnostics - evidence: `plugins_writes_checks_and_verifies_lockfile` covers write, check, frozen, custom path, tampered lock (`DADL_INVALID_LOCKFILE`), missing lock frozen failure (`DADL_LOCKFILE_MISMATCH`); kernel tamper/stale tests pass.
- [x] `dadl check`, `dadl build`, `dadl dev`, and runtime `load_model` auto-verify a sibling `dadl.lock` when present and reject mismatch/invalid lockfiles before proceeding; models without lockfiles retain current behavior - evidence: CLI lock test verifies check/build success and stale lock rejection/no output; `dev_command` and CLI tests pass; `runtime_load_model_verifies_sibling_lockfile` passes; no-lock check test passes.
- [x] Example models have up-to-date `dadl.lock` files, CI verifies frozen locks, and tests cover write/check/frozen/tamper/missing/auto-verification - evidence: `examples/issue-tracker/dadl.lock` and `examples/website/dadl.lock` generated/checked with `--frozen`; CI rust job runs both `--frozen` commands; tests pass.
- [x] Documentation and backlog status (P-10) updated - evidence: bilingual plugins/plugin-authoring/devtools and README mirrors document lockfile/flags/verification; `docs/backlog.json` P-10 status `done` with updated snapshot/next-step and regenerated roadmap pages; `node scripts/backlog.mjs check` passes.

## OpenSpec scenarios

### dadl-plugin-kernel

- [x] Preset, dependency ordering, and lock metadata / Preset expands deterministically - evidence: kernel/standard tests pass with expanded deterministic lock hash/lines.
- [x] Preset, dependency ordering, and lock metadata / Unknown dependency or cycle rejected - evidence: existing kernel cycle/unknown tests pass.
- [x] Preset, dependency ordering, and lock metadata / Versioned dependency constraints resolved - evidence: `resolves_versioned_dependency_constraints_and_rejects_conflicts` passes.
- [x] Preset, dependency ordering, and lock metadata / Lock hash covers platform and dependency graph - evidence: `lock_hash_from_lines` includes platform/ABI/schema and lock lines include dadl/abi/manifest_version/dependency constraints; example lock hashes are deterministic.
- [x] External plugin manifests, permissions, and integrity / External plugin package loads and resolves - evidence: external manifest tests and CLI external plugin test pass.
- [x] External plugin manifests, permissions, and integrity / Invalid or tampered external package rejected - evidence: existing external tamper/invalid tests pass.
- [x] External plugin manifests, permissions, and integrity / External manifest contract fields validated - evidence: external contract tests pass.
- [x] Persisted plugin lockfile schema and verification / Lockfile built from resolved plugins validates - evidence: `lockfile_builds_renders_and_validates_deterministically` passes and `render_json` is idempotent.
- [x] Persisted plugin lockfile schema and verification / Invalid or tampered lockfile rejected - evidence: `lockfile_rejects_invalid_tampered_and_stale_entries` passes malformed JSON, version/platform, tamper, stale and resolution mismatch checks.

### dadl-plugin-kernel (metadata CLI)

- [x] Plugin metadata CLI / List plugins and resolve model lock - evidence: existing CLI plugin listing/model tests pass with expanded lock metadata.
- [x] Plugin metadata CLI / External plugin directory is listed and validated - evidence: existing external CLI plugin test passes.
- [x] Plugin metadata CLI / Lockfile write, check, and frozen verification - evidence: `plugins_writes_checks_and_verifies_lockfile` covers write/check/frozen/custom path/missing/tampered/stale.
- [x] Plugin metadata CLI / Check, build, dev, and runtime enforce sibling lockfiles - evidence: CLI check/build lock tests, existing dev command tests, and runtime sibling lock test pass; no-lock model check succeeds.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --frozen`: passed
- `cargo run -p dadl-cli -- plugins --model examples/website/dadl.yaml --frozen`: passed
- `node scripts/backlog.mjs check` / `node --test scripts/backlog.test.mjs`: passed (31 items, 3 tests)
- `pnpm --dir apps/website test` / `pnpm website:parity`: 26 passed / 4 passed
- `node scripts/sdd-state.mjs check` / `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed (40/40)

## Specification deviations

- None.

## Residual gaps

- Lockfile pins plugin metadata/integrity but does not download artifacts; external plugin directories/artifacts must still be provided.
- Multi-version plugin selection remains out of scope; one active manifest per plugin id is validated against constraints.
