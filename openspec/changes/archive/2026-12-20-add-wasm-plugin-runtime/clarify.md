# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Crate/dependency** -> decision: new workspace crate `dadl-plugin-wasm` depends `dadl-kernel`, `dadl-model`, `dadl-parser`, `wasmi = "0.31"` (fallback adjust version per API), `serde`, `serde_json`; dev-dep `wat = "1"` for test modules; CLI depends `dadl-plugin-wasm`; workspace entries added.
- **WASM ABI** -> decision: guest exports `memory`; host writes input JSON UTF-8 at offset 1024 (error if >8192 bytes); calls exported `dadl_validate(ptr,len)->i64` / `dadl_render_component(ptr,len)->i64`; return i64 bits `(ptr<<32)|len`; host validates response ptr/len within memory and <=256 KiB; response JSON shape: validate `{diagnostics:[{code,path,message}]}`, render `{handled: bool, html?, head_html?, assets?:[{path,content}]}`; missing export/parse/trap/limits -> diagnostic `DADL_WASM_PLUGIN_ERROR` at section/component path.
- **Limits** -> decision: `wasmi` engine `consume_fuel(true)`, `store.add_fuel(1_000_000)` per call; `StoreLimitsBuilder::new().memory_size(1_048_576).build()` limiter; instantiate fresh store/instance per hook call so state cannot leak; module compiled once in `WasmPlugin::new` and invalid module returns `DADL_INVALID_PLUGIN` at `external.<manifest>.entry`.
- **Host imports** -> decision: linker imports `"dadl" "env_read"(i32,i32)->i64` and `"dadl" "fs_read"(i32,i32)->i64`; host reads guest key/path bytes at ptr/len (bounds checked), checks manifest `PluginPermissions`; env allowed if `environment` contains exact key or `*`, reads `std::env::var`, writes bytes at guest offset 16384 (max 16 KiB), returns packed or 0; fs path requires safe relative path (same validation as external permissions) and any `filesystem` entry `read:<path>` with target `*` or exact? Support exact or prefix directory? Decision: allow exact path or `<dir>/*`? Manifest validator currently rejects `out/*`; allow exact path or `*`; tests exact. Resolve manifest_dir.join(path), canonicalize check starts_with manifest_dir canonical? If file missing/canonicalize fails -> 0; read bytes <=16 KiB; write/pack else 0. No network import.
- **CLI integration** -> decision: `build_registry` in CLI uses `WasmPlugin::new(package)` returning `Result<WasmPlugin, Vec<Diagnostic>>`; register via `register_plugin(Arc::new(...))`; listing/debug same manifest. `dadl check --plugin-dir` with WAT hook diagnostic; CLI test uses `wat` dev-dep or builder crate helper? Add `wat` dev-dep to CLI tests maybe; or use `dadl-plugin-wasm` test helper? Simpler add CLI dev-dependency `wat`.
- **Tests/docs** -> decision: `dadl-plugin-wasm` tests build WAT fixtures via wat for validate success/diagnostic, render component, trap/fuel exhaustion/invalid module, env/fs permission allow/deny/unsafe; CLI test checks external WAT validator diagnostic or success; docs/plugins.md and docs/devtools.md update.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Network host import | Actual HTTP from WASM | Syntax declared; no import exposed (denied) | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
