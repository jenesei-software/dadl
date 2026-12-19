# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Manifest JSON shape** -> decision: same flattened shape as `PluginManifest` serialization (`id`, `version`, `dadl`, `description`, `sections`, `components`, `commands`, `includes`, `requires`) plus optional `permissions`, required `entry`, required `integrity`. External loader checks allowed keys explicitly; rejects unknown; uses `dadl-<file>` diagnostic paths `external.<filename>` / `.field`.
- **Permissions** -> decision: `PluginPermissions { filesystem: Vec<String>, network: Vec<String>, environment: Vec<String> }` with serde defaults/skip empty. Validate entries: filesystem `read:<safe-rel-path|*>` or `write:<safe-rel-path|*>`; network `http:<non-empty host|*>`; environment `[A-Za-z_][A-Za-z0-9_]*` or `*`; reject empty/unsupported syntax at `permissions.<category>.<index>`.
- **Entry/integrity** -> decision: `entry` required non-empty safe relative path ending `.wasm` (no `/abs`, `..`, `\`), resolved against manifest directory and read as bytes; `integrity` required `sha256:<64 lowercase hex>`, computed SHA-256 must equal; manifest fields populated with entry and normalized actual `sha256:...`. Directory loader scans sorted `.json` files; missing dir -> `DADL_IO_ERROR`/`DADL_INVALID_PLUGIN` diagnostic.
- **Registry/CLI**

        -> decision: external packages register as `ManifestOnlyPlugin` in this slice via `PluginRegistry::register(package.manifest)`; CLI `Cli` global `--plugin-dir` repeatable builds `standard_registry` + loaded external manifests, failing with diagnostics if loading fails. Apply registry to check/build/plugins/inspect/graph/eval/dev; CLI `plugins` human output prints permissions if non-empty and integrity if present; JSON includes new fields via serde skip-empty.

- **Lock metadata** -> decision: extend lock line with `#permissions=filesystem[a,b];network[...];environment[...]` only if non-empty and `#integrity=<value>` only if present, preserving existing lock strings for standard plugins.
- **Tests/docs** -> decision: kernel tests for valid load/digest/lock/permissions/tamper/unsafe/unknown; CLI test using temp plugin dir + `dadl plugins --plugin-dir` human/JSON and `dadl check --plugin-dir` custom section resolution (manifest-only plugin doesn't validate section so valid); update `docs/plugins.md`/`docs/devtools.md`/`README` maybe.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| WASM host execution/enforcement | Actual plugin behavior | Next P-07 slice `add-wasm-plugin-runtime` | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
