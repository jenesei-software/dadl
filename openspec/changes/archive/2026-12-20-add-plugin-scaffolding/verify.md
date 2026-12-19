# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-devtools/Cargo.toml, crates/dadl-devtools/src/lib.rs, crates/dadl-devtools/src/plugin_scaffold.rs, crates/dadl-cli/src/main.rs, crates/dadl-cli/tests/devtools_cli.rs, docs/plugin-authoring.md, docs/plugins.md, docs/devtools.md, docs/roadmap.md, README.md

Planning fingerprint: `sha256:8e7cb29ca0067816bfc7b33247a66b5227e9fd87833d4c8e8b7dd55b3b386895`

Implementation fingerprint: `sha256:b644210501f2ca8b544786a950656f546eeb8f7ee9d68afd8c218897973b56a7`

## Acceptance criteria

- [x] `dadl plugin init <dir> [--id]` creates manifest/plugin.wat/plugin.wasm/model.yaml/README.md with matching SHA-256 integrity and refuses overwriting existing files - evidence: devtools `scaffold_files_have_matching_integrity_and_metadata`, `write_scaffold_refuses_overwrite_and_build_refreshes_integrity`; CLI scaffold test asserts 5 files, manifest id/capabilities/integrity, overwrite refusal.
- [x] Scaffold plugin resolves/checks/builds rendered component via `--plugin-dir`, lock includes external integrity - evidence: CLI test runs `plugins --plugin-dir`, `check model.yaml --plugin-dir`, `plugins --model --plugin-dir`, `build ... --plugin-dir`, asserts index contains component HTML/head and resolved integrity.
- [x] `dadl plugin build <dir>` recompiles plugin.wat and refreshes manifest integrity; missing/invalid inputs fail non-zero - evidence: CLI tamper/rebuild test asserts restored integrity and successful reload; devtools test; missing plugin.wat CLI test fails with `cannot read`.
- [x] Authoring documentation and updates added; fmt/clippy/workspace tests/website tests/build/OpenSpec checks pass - evidence: `docs/plugin-authoring.md` comprehensive guide + updated plugins/devtools/roadmap/README; checks below.

## OpenSpec scenarios

### dadl-devtools

- [x] Plugin scaffolding and authoring commands / Scaffold initializes a working external plugin - evidence: CLI test file list/manifest/integrity plus `plugins --plugin-dir` listing.
- [x] Plugin scaffolding and authoring commands / Scaffold plugin validates and renders through CLI - evidence: CLI test check success, plugins model resolution, build HTML/head assertions.
- [x] Plugin scaffolding and authoring commands / Plugin build refreshes artifact and integrity - evidence: CLI tampered manifest -> `plugin build` restores integrity -> reload succeeds; devtools rebuild test.
- [x] Plugin scaffolding and authoring commands / Scaffold errors preserve safety - evidence: CLI overwrite refusal leaves manifest unchanged; missing plugin.wat build exits 1 with error; devtools overwrite/build error tests.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (devtools 2 new tests, devtools_cli 7 tests, plus workspace suites)
- `pnpm --dir apps/website test`: 13 passed (includes new `docs/plugin-authoring.md` parity page)
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-plugin-scaffolding --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Scaffold uses static WAT responses for immediate validity; guide documents replacing with real logic and rebuilding with `dadl plugin build`.

## Residual gaps

- Optional pixel screenshot diff, external JS/TS UI plugin loading, process plugins, and network host imports remain outside P-08; Rust-to-WASM build tooling in scaffold is documented (WAT built-in) rather than bundling a Rust target build.
