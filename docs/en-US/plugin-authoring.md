---
navTitle: "Plugin authoring"
---

# DADL Plugin Authoring Guide

This guide covers authoring external WebAssembly plugins for the DADL kernel, from
scaffolding through validation, locking, and site/component builds. For kernel
architecture and standard in-repo plugins see [`plugins.md`](plugins.md); for CLI flags
see [`devtools.md`](devtools.md).

## Quick start

Generate a working external plugin package:

```bash
cargo run -p dadl-cli -- plugin init my-plugin --id @acme/my-plugin
```

The scaffold writes:

- `manifest.json` — plugin metadata, capabilities, permissions, `entry`, and SHA-256
  `integrity`; `version`, `dadl`, `manifest_version`, and `abi` are derived from the
  centralized platform/ABI contract constants;
- `plugin.wat` — WAT source exporting `dadl_validate` and `dadl_render_component`;
- `plugin.wasm` — compiled artifact pinned by the manifest integrity;
- `model.yaml` — example model enabling the plugin's `example` section and rendering
  `example_widget` through `@dadl/preset-site`;
- `README.md` — package-local commands.

Run it end to end:

```bash
cargo run -p dadl-cli -- plugins --plugin-dir my-plugin
cargo run -p dadl-cli -- check my-plugin/model.yaml --plugin-dir my-plugin
cargo run -p dadl-cli -- plugins --model my-plugin/model.yaml --plugin-dir my-plugin --format json
cargo run -p dadl-cli -- build my-plugin/model.yaml --out my-plugin/dist --plugin-dir my-plugin
```

Edit `plugin.wat`, then recompile and refresh manifest integrity:

```bash
cargo run -p dadl-cli -- plugin build my-plugin
```

`plugin init` refuses to overwrite existing files. `plugin build` expects
`<dir>/plugin.wat` and `<dir>/manifest.json`, writes the manifest `entry` artifact
(default `plugin.wasm`), and updates `integrity` to the new digest.

## Package layout and manifest

Each `--plugin-dir` directory is scanned in sorted order for `*.json` manifests. Each
manifest must reference a safe relative `.wasm` `entry` (relative to the manifest
directory) and an `integrity` string of the form `sha256:<64 lowercase hex>` matching
the artifact bytes.

```json
{
  "id": "@acme/my-plugin",
  "version": "0.1.0",
  "dadl": "^0.1",
  "manifest_version": 1,
  "abi": "^1.0",
  "description": "Example external DADL wasm plugin",
  "sections": ["example"],
  "components": ["example_widget"],
  "commands": [],
  "includes": [],
  "requires": [{ "id": "@dadl/plugin-site", "version": "^0.1" }],
  "permissions": {
    "filesystem": ["read:data/config.txt"],
    "network": ["http:api.example.com"],
    "environment": ["MY_PLUGIN_TOKEN"]
  },
  "entry": "plugin.wasm",
  "integrity": "sha256:..."
}
```

Fields:

- `id`, `version`, `dadl` (platform/kernel semver requirement), `manifest_version` (`1`),
  `abi` (host ABI semver requirement such as `^1.0`), `description` — required;
- `sections`, `components`, `commands` — capability declarations used for model
  capability gating and component dispatch;
- `includes`/`requires` — preset/dependency entries resolved transitively; each entry
  is either a string id (unconstrained legacy form) or `{id, version}` with a semver
  requirement such as `^0.1`; conflicting transitive constraints fail resolution;
- `permissions` — optional typed lists validated at load:
  - `filesystem`: `read:<safe-relative-path>` / `write:<safe-relative-path>` / `read:*`
    / `write:*`;
  - `network`: `http:<host>` / `http:*`;
  - `environment`: environment variable name or `*`;
- `entry` — required safe relative `.wasm` path (no leading `/`, `..`, backslashes);
- `integrity` — required `sha256:<64 lowercase hex>` matching the artifact.

Loading rejects unknown manifest keys, missing/unsupported `manifest_version` or
incompatible `abi`, invalid dependency version requirements, invalid permission
entries, unsafe/missing entries, malformed integrity, digest mismatches, invalid
modules, and invalid semver/platform compatibility with `DADL_INVALID_PLUGIN`
diagnostics under `external.<manifest>...` paths.

Resolved plugin lock lines include contract versions, dependency constraints,
permissions, and integrity:

```text
@acme/my-plugin@0.1.0#dadl=^0.1#abi=^1.0#manifest_version=1#requires=@dadl/plugin-site@^0.1#permissions=filesystem[read:data/config.txt];network[http:api.example.com];environment[MY_PLUGIN_TOKEN]#integrity=sha256:...
```

Changing the platform/ABI version, dependency constraints, permission, config, or
artifact digest changes the deterministic lock hash and `dadl.lock`. Write/update the
sibling lockfile with `dadl plugins --model <model> --write-lock`, verify it in CI with
`--frozen`/`--check-lock` (optionally `--lockfile <path>`), and rely on automatic
verification in `dadl check`/`build`/`dev` and runtime `load_model` when a sibling
`dadl.lock` exists.

## WASM host ABI

The host (`dadl-plugin-wasm`) executes external modules sandboxed with `wasmi`:

- every hook call uses a fresh store/instance (no state leaks between calls);
- resource limits: 1,000,000 fuel, 1 MiB linear memory;
- no imports are linked except the permission-gated `dadl.env_read`,
  `dadl.fs_read`, and `dadl.http_get` below;
- guest must export `memory` plus the hook function(s) it implements:

```wat
(export "dadl_validate" (func (param i32 i32) (result i64)))
(export "dadl_render_component" (func (param i32 i32) (result i64)))
```

### Input encoding

Before calling a hook, the host:

1. serializes a JSON input value;
2. rejects inputs larger than 8 KiB;
3. writes the UTF-8 bytes at guest linear-memory offset `1024`;
4. calls the exported function with `(input_ptr = 1024, input_len)`.

Input shapes:

```json
// dadl_validate
{ "section": "example", "root": { "example": { "...": "..." } } }
```

`root` is the full document root converted to JSON; `example` is the declared section
name.

```json
// dadl_render_component
{ "component": "example_widget", "props": { "label": "Hello" } }
```

`props` is `null` when omitted. Hooks run only when the model declares the section or
site page uses a component listed in the plugin's `capabilities`.

### Output encoding

The hook returns an `i64` packing a pointer and byte length:

```text
packed = (response_ptr as u64 << 32) | (response_len as u64 as u32)
```

The host reads `response_len` bytes (max 256 KiB) at `response_ptr` inside the guest
memory, requires valid UTF-8 JSON, and maps the response:

```json
// dadl_validate response
{
  "diagnostics": [
    { "code": "DADL_EXAMPLE_ERROR", "path": "example.rule", "message": "rule failed" }
  ]
}
```

An empty `diagnostics` array means the section is valid. Reported diagnostics join
normal analyzer diagnostics and fail validation/build as usual.

```json
// dadl_render_component response
{
  "handled": true,
  "html": "<div class=\"example-widget\">Rendered by wasm plugin</div>",
  "head_html": "<style>.example-widget{padding:1rem}</style>",
  "assets": [
    { "path": "assets/example-widget.css", "content": ".example-widget{}" }
  ]
}
```

Return `{ "handled": false }` to decline a component name. `html` is inserted into the
page, `head_html` into `<head>`, and `assets` are validated as safe relative output
paths and merged/deduped by the site builder.

### Resource and failure behavior

- invalid module at load -> `DADL_INVALID_PLUGIN` at
  `external.<manifest>.entry`;
- trap, out-of-fuel, memory limit, missing export/memory, out-of-bounds response,
  invalid JSON, or malformed response shape -> `DADL_WASM_PLUGIN_ERROR` at the section
  or component path (no panic, no partial output);
- a plugin cannot read host files/env/network unless it declares permissions and calls
  an allowed host import.

## Permission-gated host imports

Imports are declared from module `dadl`. Only these functions exist:

```wat
(import "dadl" "env_read" (func $env_read (param i32 i32) (result i64)))
(import "dadl" "fs_read" (func $fs_read (param i32 i32) (result i64)))
(import "dadl" "http_get" (func $http_get (param i32 i32) (result i64)))
```

All take `(ptr, len)` pointing to a UTF-8 key/path/URL in guest memory and return a
packed `(ptr << 32) | len` value written by the host at guest offset `16384` (max
16 KiB), or `0` when denied/missing/invalid.

- `env_read` is allowed only when `permissions.environment` contains the exact key or
  `*`; it reads the host process environment variable and returns its value.
- `fs_read` is allowed only for a safe relative path matching a
  `permissions.filesystem` entry `read:<path>` (or any safe path when `read:*` is
  declared). The resolved canonical file must stay inside the plugin manifest directory
  and be at most 16 KiB; otherwise it returns `0`.
- `http_get` performs a blocking HTTP(S) GET with 5-second connect/read timeouts and a
  16 KiB response body limit. It is allowed only when the manifest
  `permissions.network` contains `http:<host>` matching the URL host (case-insensitive)
  or `http:*`; denied hosts fail before any connection is opened. Only 2xx responses
  return body bytes; redirects are not followed, and failures/oversize responses return
  `0`.
- `write:<path>` permissions are validated but no filesystem write import is exposed
  yet.

### WAT example

The generated `plugin.wat` shows both hooks with static JSON responses:

```wat
(module
  (memory (export "memory") 2)
  (data (i32.const 40960) "{\"diagnostics\":[]}")
  (data (i32.const 41100) "{\"assets\":[],\"handled\":true,\"head_html\":\"<style>.example-widget{padding:1rem;border:1px solid #7cc2f5;border-radius:8px}</style>\",\"html\":\"<div class=\\\"example-widget\\\">Rendered by wasm plugin</div>\"}")
  (func (export "dadl_validate") (param i32 i32) (result i64)
    (i64.const 175921860444178))
  (func (export "dadl_render_component") (param i32 i32) (result i64)
    (i64.const 176523155865799))
)
```

For real logic, compile Rust/C/Zig/WAT to a WASI-less `.wasm` exporting `memory`,
`dadl_validate`/`dadl_render_component` with signature `(i32, i32) -> i64` and
importing only the allowed `dadl` host functions. Update `manifest.json` capabilities and
`permissions` to match what the module needs.

If you edit `plugin.wat` only, run `dadl plugin build <dir>` (uses the built-in `wat`
compiler) or replace `plugin.wasm` and recompute the digest manually:

```powershell
(Get-FileHash plugin.wasm -Algorithm SHA256).Hash.ToLower()
# prefix with sha256:
```

```bash
sha256sum plugin.wasm
```

and set `"integrity": "sha256:<lowercase-hex>"` in `manifest.json`.

## CLI workflow

```bash
# list standard + external manifests (permissions/integrity shown)
dadl plugins --plugin-dir ./my-plugin

# resolve a model's plugins and lock hash
dadl plugins --model ./my-plugin/model.yaml --plugin-dir ./my-plugin --format json

# validate with external section hooks
dadl check ./my-plugin/model.yaml --plugin-dir ./my-plugin

# build pages with external component hooks
dadl build ./my-plugin/model.yaml --out ./my-plugin/dist --plugin-dir ./my-plugin

# other plugin-aware commands accept the same flag
dadl inspect ./model.yaml --plugin-dir ./my-plugin
dadl plugin build ./my-plugin
```

`--plugin-dir` is global and repeatable for `check`, `build`, `plugins`, `inspect`,
`graph`, `eval`, and `dev`.

## Authoring an in-repo Rust plugin

Standard plugins live in Rust crates and register kernel manifests/hooks directly. See
`crates/dadl-plugin-wordmark` (component hook + assets), `crates/dadl-plugin-site`
(section validation + build), and `crates/dadl-standard-plugins` (registry/presets):

1. Create a crate depending on `dadl-kernel`/`dadl-model`/`dadl-parser`.
2. Build a `PluginManifest` (`PluginManifest::new(...)`, `with_requires`/`with_includes`,
   capabilities sections/components/commands).
3. Implement `dadl_kernel::Plugin`:
   - `manifest(&self)`;
   - `validate_section(&self, section, root, diagnostics)` for custom root sections;
   - `render_component(&self, component, props)` for site components.
4. Register it via `PluginRegistry::register_plugin(Arc::new(MyPlugin))`, or add it to
   `dadl-standard-plugins` / a preset if it should be standard.
5. Add analyzer/build tests like `crates/dadl-plugin-docs` and `crates/dadl-plugin-site`.

In-repo plugins are trusted code in the same process; external plugins should use the
WASM package format so integrity, limits, and permission-gated imports apply.

## Diagnostics and troubleshooting

| Symptom / code | Cause | Fix |
|---|---|---|
| `DADL_INVALID_PLUGIN` at `external.<manifest>.entry` | missing/unsafe entry, missing artifact, invalid wasm module | keep entry a safe relative `.wasm`, compile valid module |
| `DADL_INVALID_PLUGIN` at `external.<manifest>.integrity` | malformed digest or artifact changed | rerun `dadl plugin build <dir>` or update digest |
| `DADL_INVALID_PLUGIN` at `external.<manifest>.permissions.*` | unsupported permission syntax | use `read:/write:` path or `*`, `http:<host>`, env name |
| `DADL_INVALID_PLUGIN` at `external.<manifest>.<key>` | unknown manifest field | remove typo/unsupported field |
| `DADL_WASM_PLUGIN_ERROR` at section/component | trap, out of fuel/memory, missing export/memory, malformed response JSON, oversized response | check exports/signatures, response shape/size, loops/fuel |
| `DADL_MISSING_CAPABILITY` at section | model declares section without enabling plugin listed in manifest | add plugin id to model `plugins` or use `--plugin-dir` for external package |
| `DADL_UNKNOWN_PLUGIN` | plugin manifest not loaded | pass `--plugin-dir <dir>` containing its `*.json` manifest |
| `DADL_WASM_DIAGNOSTIC`/plugin diagnostic code | hook returned a validation diagnostic | inspect path/message from guest response |

For more architecture/security details see [`plugins.md`](plugins.md) and
[`diagnostics.md`](diagnostics.md).
