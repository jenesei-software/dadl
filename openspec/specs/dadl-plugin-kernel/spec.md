# dadl-plugin-kernel Specification

## Purpose
Define the plugin-first DADL kernel: plugin manifests and declarations, versioned
resolution with preset/dependency ordering and deterministic lock metadata, capability
gating of model sections, and plugin metadata CLI inspection.

## Requirements

### Requirement: Plugin manifests and declarations

The kernel SHALL parse root `plugins` entries as ids or `{id, version?, config?}`
mappings. Manifests MUST declare id, semver version, `dadl` platform requirement,
`manifest_version`, `abi` host ABI requirement, optional dependencies, and sections;
kernels/plugins/scaffolds derive version contracts from centralized constants.
Malformed, duplicate/unknown, version/schema/ABI-incompatible manifests MUST report
path-scoped `DADL_INVALID_PLUGIN`/`DADL_UNKNOWN_PLUGIN` diagnostics.

#### Scenario: Valid plugin declarations

- **WHEN** a model declares string ids or `{id, version?, config?}` entries matching registered compatible plugins
- **THEN** the kernel resolves those plugins and accepts the declarations

#### Scenario: Unknown or invalid plugin declarations

- **WHEN** a model declares malformed entries, duplicate/unknown ids, invalid version constraints, or an incompatible kernel requirement
- **THEN** validation fails with path-scoped plugin diagnostics at `plugins` or `plugins.<index>...`

#### Scenario: Manifest schema and host ABI validated

- **WHEN** a manifest has an unsupported `manifest_version` or an `abi` requirement not matching the host ABI
- **THEN** registration or external loading fails with `DADL_INVALID_PLUGIN` naming the manifest/schema/ABI incompatibility

### Requirement: Preset, dependency ordering, and lock metadata

The kernel MUST expand `includes`/`requires` transitively, order dependencies before
dependents, reject cycles, validate optional semver constraints against the active
manifest, and compute a deterministic lock hash covering platform/ABI/schema, dependency
constraints, id/version/config/permissions/integrity. Invalid/conflicting constraints
MUST fail path-scoped `DADL_INVALID_PLUGIN`; only explicitly registered manifests
resolve.

#### Scenario: Preset expands deterministically

- **WHEN** a model enables a registered preset/manifest with includes and dependencies
- **THEN** resolution includes dependencies before dependents deterministically and yields a stable lock hash across repeated/equivalent models

#### Scenario: Unknown dependency or cycle rejected

- **WHEN** registered plugin manifests form an include/dependency cycle or reference a missing plugin
- **THEN** resolution reports a path-scoped `DADL_INVALID_PLUGIN` diagnostic instead of silently omitting plugins

#### Scenario: Versioned dependency constraints resolved

- **WHEN** registered plugins declare versioned `requires`/`includes` constraints and a model resolves them transitively
- **THEN** matching constraints resolve deterministically, while invalid or conflicting constraints fail with `DADL_INVALID_PLUGIN` before model validation

#### Scenario: Lock hash covers platform and dependency graph

- **WHEN** resolved plugins are hashed with changed platform/ABI/manifest schema or dependency constraints
- **THEN** the deterministic lock hash and lock lines change accordingly, while equivalent resolutions stay stable

### Requirement: Capability-gated model sections

The analyzer MUST accept only envelope keys (`version`, `application`, `plugins`) plus
root sections provided by enabled resolved plugins. Bare envelopes without feature
sections MUST be valid. Using a known section whose provider plugin is not enabled MUST
fail with `DADL_MISSING_CAPABILITY` at that section path naming provider plugin(s);
unknown keys MUST remain `DADL_UNKNOWN_PROPERTY`. Existing section validators still run
for enabled/declared sections.

#### Scenario: Bare kernel rejects feature sections

- **WHEN** a model without plugins declares `entities` or another feature section
- **THEN** validation fails with `DADL_MISSING_CAPABILITY` at that section path and names the required standard plugin/preset

#### Scenario: Explicit plugin enables only its capability

- **WHEN** a model enables only `@dadl/plugin-data-core` with `entities` and also declares `permissions`
- **THEN** `entities` is accepted while `permissions` fails with `DADL_MISSING_CAPABILITY` until `@dadl/plugin-permissions` or `@dadl/preset-app` is enabled

#### Scenario: Preset preserves standard app validation

- **WHEN** a standard app model declares plugins including `@dadl/preset-app`
- **THEN** entities/permissions/workflows/views validate and normalize as before

### Requirement: Plugin metadata CLI

The CLI SHALL provide `dadl plugins [--model <path>] [--format human|json]` and global
repeatable `--plugin-dir`; without a model list manifests, with a model resolve/print
plugins and lock hash. With `--model` support `--lockfile`, `--write-lock`, and
`--check-lock`/`--frozen`; write updates the deterministic lockfile, frozen validates
without writing, and existing sibling locks are verified by check/build/dev/runtime
loading.

#### Scenario: List plugins and resolve model lock

- **WHEN** a user runs `dadl plugins` and `dadl plugins --model examples/issue-tracker/dadl.yaml` in human or JSON format
- **THEN** the registry listing or resolved lock metadata is emitted with the expected deterministic hash and non-zero failure on unknown plugin declarations

#### Scenario: External plugin directory is listed and validated

- **WHEN** `dadl plugins --plugin-dir <dir>` runs against a directory of external manifests
- **THEN** valid external plugins appear alongside standard plugins and invalid packages fail diagnostics before command work

#### Scenario: Lockfile write, check, and frozen verification

- **WHEN** `dadl plugins --model <path> --write-lock` writes a lockfile and later `--check-lock`/`--frozen` runs (optionally with `--lockfile`)
- **THEN** the written lockfile contains schema/platform/ABI/plugin entries, check succeeds, and missing/invalid/stale/tampered lockfiles fail non-zero with path-scoped diagnostics without modifying files

#### Scenario: Check, build, dev, and runtime enforce sibling lockfiles

- **WHEN** `dadl check`/`build`/`dev` or runtime `load_model` runs on a model with an existing sibling `dadl.lock` that is valid or stale/tampered
- **THEN** the valid lock proceeds normally while stale/tampered lockfiles are rejected with diagnostics before schema/runtime work; models without lockfiles keep prior behavior

### Requirement: Plugin section validation hooks

The kernel SHALL support registering plugin implementations implementing a `Plugin`
trait with a `validate_section(section, root, diagnostics)` hook defaulting to no-op.
The analyzer MUST invoke the hook for each declared root section provided by an enabled
plugin (after resolution), preserving diagnostics alongside built-in section validators.

#### Scenario: Enabled plugin validator runs for its section

- **WHEN** a model enables a plugin providing a custom root section and declares that section
- **THEN** the plugin's section validator runs and its diagnostics participate in model validity

#### Scenario: Disabled plugin validator does not run

- **WHEN** a model declares a custom section without enabling its provider plugin
- **THEN** the section fails with `DADL_MISSING_CAPABILITY` and no plugin validator for that disabled section is invoked

### Requirement: Plugin component render hook

The kernel SHALL expose `ComponentRender` (`html`, `head_html`, `assets`) and
`ComponentAsset` (`path`, `content`) plus a default-no-op `Plugin::render_component`
hook. `PluginRegistry::render_component(component, props)` MUST dispatch to registered
plugin implementations and return the first renderer result/error deterministically.

#### Scenario: Component plugin supplies markup, head, and assets

- **WHEN** a plugin implements `render_component` for its component name and the registry dispatches that component
- **THEN** the kernel returns the plugin's HTML/head/assets and no result for unknown or unhandled components

#### Scenario: Component renderer error propagates

- **WHEN** a component plugin returns a diagnostic/error for invalid props during rendering
- **THEN** the registry returns that error to the caller instead of silent fallback

### Requirement: External plugin manifests, permissions, and integrity

The kernel SHALL load external JSON manifests with explicit `manifest_version`/`abi`,
optional `permissions`, required safe relative `.wasm` `entry`, and required
`sha256:<64 hex>` `integrity`. Loading MUST reject unknown fields, invalid schema/ABI,
permissions/entries/dependency requirements, missing artifacts, or digest mismatches
with `DADL_INVALID_PLUGIN` at external paths, and include permissions/integrity in lock
lines/hash.

#### Scenario: External plugin package loads and resolves

- **WHEN** `--plugin-dir` contains a valid manifest and matching `.wasm` artifact and the model enables its plugin id
- **THEN** `dadl plugins`/`check` resolve the external plugin, list its capabilities/permissions, and lock lines include its integrity digest

#### Scenario: Invalid or tampered external package rejected

- **WHEN** an external manifest has unknown keys, invalid permission entries, unsafe/missing entry, malformed integrity, or a digest mismatch
- **THEN** loading fails with `DADL_INVALID_PLUGIN` diagnostics at the offending external manifest path and commands exit non-zero

#### Scenario: External manifest contract fields validated

- **WHEN** an external manifest omits `manifest_version`/`abi`, or declares an unsupported schema or incompatible ABI
- **THEN** loading fails with `DADL_INVALID_PLUGIN` at the corresponding external manifest field path

### Requirement: Model section compilation and validation hooks

The kernel `Plugin` trait SHALL expose default-no-op `compile_section(section, root,
model, diagnostics) -> Option<SectionContribution>` and `validate_model(model,
diagnostics)` hooks, where `SectionContribution` carries normalized entities,
permissions, workflows, or views models. The analyzer MUST call enabled providers'
hooks for declared sections in dependency order and apply contributions instead of
hardcoded section validators.

#### Scenario: Enabled plugin owns section normalization

- **WHEN** a model enables standard plugins and declares entities, permissions, workflows, views, or computed fields
- **THEN** the corresponding plugin's segment/model hook performs validation/normalization, preserving existing diagnostics and normalized model output

#### Scenario: Disabled capability is not validated

- **WHEN** a model declares entities without enabling the data-core plugin
- **THEN** only `DADL_MISSING_CAPABILITY` gating occurs and no data-core parser/validator hook runs

### Requirement: Provider capability metadata and model plugin snapshot

`PluginCapabilities` SHALL support optional `providers` descriptors (`storage:*`,
`runtime:*`, `web-runtime:*`) with manifest builder support. `ApplicationModel` SHALL
store resolved `plugins` ids and optional `plugin_lock` (omitted from canonical JSON
when empty/None), populated by analyzer from kernel resolution.

#### Scenario: Model records resolved plugins and lock

- **WHEN** a document declares `@dadl/preset-app` or explicit standard plugins
- **THEN** normalized `ApplicationModel` contains deterministic resolved plugin ids and lock hash while plugin-free models retain unchanged canonical JSON

### Requirement: Persisted plugin lockfile schema and verification

The kernel SHALL provide a versioned `Lockfile` JSON schema (`lock_version: 1`) with
platform/ABI/schema versions, deterministic `lock_hash`, and ordered `LockedPlugin`
entries. Parse/validation MUST reject malformed JSON, unsupported versions, duplicate
IDs, and hash mismatches with `DADL_INVALID_LOCKFILE`; comparison with resolved
plugins/model MUST report stale/tampered locks with `DADL_LOCKFILE_MISMATCH`.
Runtime/model loading MUST verify sibling lockfiles.

#### Scenario: Lockfile built from resolved plugins validates

- **WHEN** a lockfile is built from resolved plugins and rendered/parsed
- **THEN** rendering is deterministic, schema/platform/ABI/entries match resolution, and validation/verification succeeds

#### Scenario: Invalid or tampered lockfile rejected

- **WHEN** lock JSON is malformed, has unsupported versions, duplicate plugin IDs, an internal hash mismatch, or differs from resolved plugins/model plugins
- **THEN** lockfile parse/validation/verification returns path-scoped `DADL_INVALID_LOCKFILE` or `DADL_LOCKFILE_MISMATCH` diagnostics
