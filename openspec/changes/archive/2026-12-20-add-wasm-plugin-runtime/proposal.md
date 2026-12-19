## Why

External manifests are integrity-checked but manifest-only; P-07 requires sandboxed
WASM runtime plugin execution with capability permissions and resource limits. A WASM
host lets external plugins contribute section validation and site components without
host filesystem/network access beyond declared permissions.

## What Changes

- Add crate `dadl-plugin-wasm` implementing `Plugin` over `ExternalPluginPackage`:
  - compiles `.wasm` at load with `wasmi`; fresh store/instance per hook call;
  - JSON ABI in linear memory (`dadl_validate(input_ptr, input_len) -> i64`,
    `dadl_render_component(...) -> i64`; packed pointer/length JSON response);
  - fuel limit (1M) and memory limit (1 MiB), trap/fuel/malformed response diagnostics
    `DADL_WASM_PLUGIN_ERROR`, invalid module rejected at load `DADL_INVALID_PLUGIN`;
  - maps JSON diagnostic/component responses to kernel `Diagnostic`/`ComponentRender`.
- Implement permission-gated host imports:
  - `dadl.env_read(ptr,len)` requires `environment` exact key or `*`;
  - `dadl.fs_read(ptr,len)` requires `filesystem` `read:<relative|*>` matching and safe
    relative path within manifest directory/byte cap;
  - no other imports/network; denied/failed reads return `0`.
- Wire CLI `--plugin-dir` loader to register `WasmPlugin` instances instead of
  manifest-only descriptors; add kernel/CLI tests and docs.

## Capabilities

- `dadl-wasm-plugin-host` (new): sandboxed WASM hook ABI, limits/errors, permission
  host imports, CLI execution integration.

## Assumptions

- ABI: input JSON written at guest offset 1024 (max 8 KiB); response returned packed as
  `(ptr << 32) | len`; host env/fs results written at offset 16384 (max 16 KiB).
- Manifest section/component capabilities gate which hooks are meaningful; analyzer and
  site builder already dispatch through `Plugin` trait.
- Network permissions are declared/validated but no network host import exists yet (all
  network access denied by sandbox).
