# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-plugin-wasm/**, crates/dadl-cli/Cargo.toml, crates/dadl-cli/src/main.rs, crates/dadl-cli/tests/plugins_cli.rs, docs/plugins.md, docs/devtools.md, docs/roadmap.md, README.md

Planning fingerprint: `sha256:241e8b58de4c6f0a1a86596c212c82cac97e627170a08947789d6162b2d99f1d`

Implementation fingerprint: `sha256:5d48d2ef6d74ce196aafd5f8f05129cc630c9e9dce47cac82ed296147b2ca391`

## Acceptance criteria

- [x] `dadl-plugin-wasm` compiles/validates external `.wasm` packages at load and implements `validate_section`/`render_component` hooks via documented JSON memory ABI with fuel/memory limits, mapping diagnostics/assets/head/html and reporting invalid modules/traps/limits/malformed JSON as `DADL_INVALID_PLUGIN`/`DADL_WASM_PLUGIN_ERROR` - evidence: crate tests `runs_validate_and_render_hooks_with_diagnostics_and_assets` and `rejects_invalid_modules_traps_and_loops`; fresh store/instance per invocation; CLI external check test exercises WAT diagnostic.
- [x] Permission-gated host imports enforce manifest `environment` and `filesystem` read permissions and deny undeclared/unsafe reads with `0`; no network/ambient imports exposed - evidence: crate `enforces_env_and_fs_read_permissions` asserts allowed env+file returns success, empty permissions and wrong path return denied diagnostic; host imports only `dadl.env_read`/`dadl.fs_read` registered.
- [x] CLI `--plugin-dir` registers/runs `WasmPlugin` instances instead of manifest-only descriptors and surfaces hook diagnostics in check; invalid/tampered packages fail before work - evidence: `build_registry` uses `WasmPlugin::new` + `register_plugin`; CLI `plugins_loads_external_manifest_directory_and_reports_integrity` asserts valid WAT validation, diagnostic response failure, tampered integrity failure.
- [x] Tests/docs updated; fmt/clippy/workspace tests/website tests/build/OpenSpec checks pass - evidence: checks below.

## OpenSpec scenarios

### dadl-wasm-plugin-host

- [x] Sandboxed WASM plugin host / WASM validate and render hooks execute - evidence: crate tests diagnostics + component render assets/head/html; CLI WAT validation test.
- [x] Sandboxed WASM plugin host / WASM traps and limits fail safely - evidence: crate invalid module, infinite loop fuel exhaustion, oversized memory instantiation diagnostics; malformed JSON path also handled by `invoke` error mapping.
- [x] Permission-gated WASM host imports / Declared environment and filesystem reads allowed - evidence: crate permissions test with declared env key + `read:data.txt` returns empty diagnostics.
- [x] Permission-gated WASM host imports / Undeclared or unsafe reads denied - evidence: crate permissions test with empty permissions and mismatched path returns `DADL_WASM_DENIED`; fs path validated safe relative and canonicalized inside manifest dir.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (dadl-plugin-wasm 3, plugins_cli 4, plus workspace suites)
- `pnpm --dir apps/website test`: 13 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-wasm-plugin-runtime --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Network permissions are validated/declared but no network host import is exposed (sandbox denies network access); documented as follow-up.

## Residual gaps

- Network host imports (HTTP) and external JS/TS UI plugin loading remain future work beyond P-07 WASM runtime scope; P-08 plugin scaffolding/templates are next by roadmap.
