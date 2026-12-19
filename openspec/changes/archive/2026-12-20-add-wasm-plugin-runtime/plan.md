# Plan

## Approach

1. **Workspace crate** `crates/dadl-plugin-wasm`:
   - `WasmPlugin` holds `PluginManifest`, `wasm_bytes`, `manifest_dir`,
     `PluginPermissions`; `WasmPlugin::new(ExternalPluginPackage) -> Result<Self,
     Vec<Diagnostic>>` compiles module via wasmi and rejects invalid `.wasm`.
   - Invocation helper creates fresh `Engine` config (fuel), `Store` with limits/fuel,
     `Linker` with `env_read`/`fs_read`, instantiates module, writes input JSON at
     offset 1024, calls export with `(ptr,len)`, unpacks `(ptr,len)` response i64,
     reads/parses JSON with bounds/size checks.
   - `Plugin::validate_section` calls `dadl_validate`, maps response diagnostics;
     `Plugin::render_component` calls `dadl_render_component`, maps handled/html/head/
     assets.
2. **Permission host imports** inside crate:
   - `env_read`: exact env key or `*`, values via `std::env::var`;
   - `fs_read`: `read:<path>` exact path (or `*` with safe path), safe relative path
     under manifest dir, max 16 KiB;
   - denied/failed returns 0; guest memory writes bounds checked.
3. **CLI integration** (`crates/dadl-cli`): build registry uses
   `WasmPlugin::new(package)` + `register_plugin`; add dev-dep `wat` for CLI test that
   exercises external WAT validator/error.
4. **Docs/tests**: crate unit/integration tests, CLI test, docs/plugins.md and
   docs/devtools.md updates; verification checks.

## Affected files

- `Cargo.toml`, `crates/dadl-plugin-wasm/**` (new)
- `crates/dadl-cli/Cargo.toml`, `crates/dadl-cli/src/main.rs`,
  `crates/dadl-cli/tests/plugins_cli.rs`
- `docs/plugins.md`, `docs/devtools.md`, `README.md`

## Documentation impact

- `docs/plugins.md`: external plugin WASM ABI, hooks, limits/errors, host permission
  imports/enforcement.
- `docs/devtools.md`: `--plugin-dir` executes WASM validators/components; diagnostics.
- `README.md`: mention sandboxed external WASM plugin support.

## Decisions and alternatives

- `wasmi` interpreter provides fuel/memory limiting with small footprint/no native
  toolchain; fresh instance per hook for determinism/isolation.
- Fixed-offset linear-memory JSON ABI keeps plugin authoring simple and host bounds
  checks centralized; response size cap prevents abuse.
- Permission checks happen in host imports (deny by default); network has no import.
- Module compiled at load so corrupt/tampered wasm fails before command work.

## Compatibility, risks, rollback

- External packages without wasm hooks? All external manifests require entry/integrity
  and a valid wasm module; manifest-only external packages from previous slice can
  provide a trivial module or fail clearly if invalid.
- Risk: wasmi API version differences -> adapt compile errors; test fuel/trap behavior.
- Rollback: remove crate/dependency/CLI switch/tests/docs; return to manifest-only.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/website test` and build (sanity)
- OpenSpec/SDD checks after verify.md
