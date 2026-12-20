# dadl-wasm-plugin-host Specification

## Purpose
Define the sandboxed WebAssembly host for external DADL plugins: JSON memory ABI hooks,
resource limits and diagnostics, permission-gated host imports, and CLI execution
integration.

## Requirements

### Requirement: Sandboxed WASM plugin host

The repository SHALL provide `dadl-plugin-wasm` implementing kernel `Plugin` over
integrity-verified external packages. It MUST compile `.wasm` at load, run
`dadl_validate`/`dadl_render_component` hooks in fresh fuel/memory-limited instances via
the JSON memory ABI, map responses to diagnostics/component render, and report invalid
modules, traps, limits, or malformed JSON with `DADL_INVALID_PLUGIN`/
`DADL_WASM_PLUGIN_ERROR`. CLI `--plugin-dir` MUST execute these plugins.

#### Scenario: WASM validate and render hooks execute

- **WHEN** an external package exports valid `dadl_validate`/`dadl_render_component` hooks and a model/build dispatches them
- **THEN** section diagnostics and component HTML/head/assets flow through normal analyzer/build behavior

#### Scenario: WASM traps and limits fail safely

- **WHEN** a hook exceeds fuel/memory limits, traps, returns malformed JSON, or the module is invalid
- **THEN** load/execution reports `DADL_INVALID_PLUGIN` or `DADL_WASM_PLUGIN_ERROR` at the hook path without panicking or partial output

### Requirement: Permission-gated WASM host imports

The WASM host SHALL provide only declared capability host imports:
`dadl.env_read` requires `environment` exact key or `*`; `dadl.fs_read` requires
`filesystem` `read:<relative-path|*>`, safe path inside the manifest directory, and a
size cap. Undeclared/failed/unsafe reads MUST return `0`; no network or ambient
filesystem access is exposed.

#### Scenario: Declared environment and filesystem reads allowed

- **WHEN** a plugin declares matching `environment`/`filesystem` read permissions and its hook calls the host imports
- **THEN** host returns the requested env/file bytes for the plugin to consume

#### Scenario: Undeclared or unsafe reads denied

- **WHEN** a hook requests an undeclared env key, undeclared/unsafe path, or path outside the manifest directory
- **THEN** the host import returns `0` and no value leaks into guest memory

### Requirement: Permission-gated WASM HTTP host import

The WASM plugin host SHALL expose `dadl.http_get(url_ptr, url_len) -> i64` performing an
HTTP(S) GET only when manifest `network` permissions include `http:<host>` matching the
URL host or `http:*`. Requests use 5s timeouts, no redirects, and a 16 KiB body bound;
success returns packed `(HOST_OUTPUT_OFFSET, len)` with the 2xx body, otherwise 0.

#### Scenario: Allowed host fetches response

- **WHEN** a WASM plugin declares `network: ["http:127.0.0.1"]` and calls `dadl.http_get` for a local HTTP server returning a JSON response
- **THEN** the host performs the GET, writes response bytes into guest memory, and the plugin render hook succeeds

#### Scenario: Undeclared host is denied before connection

- **WHEN** a plugin without matching network permission calls `dadl.http_get`
- **THEN** the host returns 0 without connecting to the server and the plugin sees no ambient network access
