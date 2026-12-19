## Why

P-07 requires external plugin loading with explicit capabilities, permissions, and
artifact integrity. The kernel currently resolves only in-process manifests; external
plugins need a validated manifest format, artifact digest checks, permission metadata,
and CLI discovery before sandboxed execution can be added.

## What Changes

- Extend `PluginManifest`/`ResolvedPlugin` with optional `permissions`
  (`filesystem`, `network`, `environment`), `entry`, and `integrity` metadata; include
  canonical permissions and integrity in lock lines/hash.
- Add kernel external manifest loader for a plugin directory:
  - validates manifest JSON shape/unknown keys;
  - validates permission entries (`filesystem` `read:`/`write:` safe path or `*`;
    `network` `http:<host>`/`http:*`; `environment` env name/`*`);
  - requires safe relative `.wasm` `entry` and `sha256:<hex>` `integrity`, computes
    artifact digest, rejects missing/mismatched artifacts with diagnostics.
- Add global CLI `--plugin-dir <DIR>` for `check`, `build`, `plugins`, `inspect`,
  `graph`, `eval`, `dev`: external manifests/artifacts are loaded into the registry and
  listed/resolved with model declarations (manifest-only execution until the WASM host
  slice).
- Add kernel/CLI tests and update docs.

## Capabilities

- `dadl-plugin-kernel` (modified/added): external manifest loading, permissions,
  integrity, lock metadata, `--plugin-dir` CLI discovery.

## Assumptions

- External manifest JSON uses the flattened manifest shape (`sections`, `components`,
  `commands`) plus `permissions`, `entry`, `integrity`.
- `entry` is relative to the manifest file directory and must end in `.wasm`; `integrity`
  is mandatory `sha256:<64 lowercase hex>` matching artifact bytes.
- Permission syntax is validated now; enforcement/imports arrive with the WASM runtime
  slice (no external side effects happen in manifest-only slice).
