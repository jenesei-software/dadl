# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Kernel crate** -> decision: add workspace crate `dadl-kernel` depending on `dadl-model`, `dadl-parser`, `semver`, `sha2`, `serde_json`; analyzer/runtime/CLI use it. Export `PluginRegistry`, `PluginManifest`, `PluginDeclaration`, `ResolvedPlugins`, `ResolvedPlugin`, `PluginCapabilities`, `KERNEL_VERSION`, diagnostics helper.
- **Standard registry** -> decision: in-repo descriptors: `@dadl/plugin-data-core` (section `entities`, version 0.1.0), `@dadl/plugin-permissions` (`permissions`), `@dadl/plugin-workflows` (`workflows`), `@dadl/plugin-views` (`views`), `@dadl/preset-app` (includes those four). All require DADL `^0.1` compatible with kernel version `0.1.0`. `PluginRegistry::standard()` returns them; `PluginRegistry::new()` empty for custom tests; `register` supports custom manifests.
- **Plugin declaration syntax** -> decision: `plugins` optional sequence; entries are non-empty strings or mappings with required `id`, optional semver `VersionReq` string `version`, optional opaque JSON-compatible `config`; unknown mapping keys report `DADL_UNKNOWN_PROPERTY`; malformed entries/duplicate declarations/invalid version req/manifest incompatible with kernel version report `DADL_INVALID_PLUGIN`; unknown ids report `DADL_UNKNOWN_PLUGIN`; diagnostics paths `plugins`, `plugins.<index>`, or `plugins.<index>.id`/`.version`/`.config` as appropriate.
- **Resolution/lock** -> decision: recursively expand `includes` and `requires` dependencies (dependencies before dependents, deterministic DFS declaration order with sorted fallback for dependencies); cycles/missing dependencies produce `DADL_INVALID_PLUGIN` diagnostics; config canonicalized as sorted-key JSON; lock material is ordered lines `id@version` plus `id#config=<json>` when config present; hash is `sha256:<hex>`; ResolvedPlugins exposes ordered plugins and hash. Kernel version compatibility uses `semver::VersionReq` parsed from manifest `dadl` field against `KERNEL_VERSION`; declaration `version` requirement matched against manifest version.
- **Capability gating** -> decision: analyzer calls kernel `resolve_raw`/`resolve_declarations`; envelope keys always allowed; section key accepted if resolved plugin provides it; if any registered plugin provides section but not enabled => `DADL_MISSING_CAPABILITY` at section path message lists provider id(s) and `@dadl/preset-app` suggestion when standard; otherwise `DADL_UNKNOWN_PROPERTY`. Bare model `version`+`application` (no entities) is valid with empty entities map; when data-core plugin enabled or `entities` key present, existing entity validation runs and requires entities; permissions/workflows/views validation runs as before when sections present/enabled. Invalid models still report section-level diagnostics alongside missing-capability diagnostics.
- **CheckResult** -> decision: add `plugins: Vec<String>` (resolved ids in order) and `plugin_lock: Option<String>` (`None` when no plugins resolved) to `CheckResult`; model canonical JSON unchanged (plugins envelope not part of ApplicationModel in this slice).
- **CLI** -> decision: add `dadl plugins [--model <path>] [--format human|json]`; no model lists registry manifests (`plugins` array JSON); with model parses YAML/JSON via parser and resolves plugins with standard registry, prints resolved ids/versions + lock hash, exits 1 with diagnostics on errors (JSON error envelope/format consistent with CLI check simple human/json; exact fields documented in docs/devtools).
- **Migration of fixtures** -> decision: add `plugins: ["@dadl/preset-app"]` to examples/templates and inline runtime/CLI test models; analyzer unit tests shadow `check_document` with a helper injecting preset unless source already declares `plugins`, while new kernel tests call strict `super::check_document`; invalid fixtures may omit plugins (still fail, expected diagnostics preserved; missing-capability diagnostic may also appear). Update docs/language, docs/devtools, docs/plugins status, README.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| External plugin loading | Third-party plugins | Out of scope; standard in-repo descriptors only | architect |
| Runtime/UI plugin hooks | Feature extraction | Next change `extract-standard-plugins`/site plugins | architect |
| Config semantics | Plugin behavior | Config accepted/canonicalized/locked only; unused this slice | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
