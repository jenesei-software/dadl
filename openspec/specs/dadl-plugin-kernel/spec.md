# dadl-plugin-kernel Specification

## Purpose
Define the plugin-first DADL kernel: plugin manifests and declarations, versioned
resolution with preset/dependency ordering and deterministic lock metadata, capability
gating of model sections, and plugin metadata CLI inspection.

## Requirements

### Requirement: Plugin manifests and declarations

The kernel SHALL parse an optional root `plugins` sequence of id strings or
`{id, version?, config?}` mappings. Manifests MUST declare id, semver version,
compatible `dadl` requirement, optional includes/requires, and provided sections.
Malformed entries, duplicate/unknown ids, invalid or mismatched version constraints, or
incompatible manifests MUST report path-scoped `DADL_INVALID_PLUGIN` or
`DADL_UNKNOWN_PLUGIN` diagnostics.

#### Scenario: Valid plugin declarations

- **WHEN** a model declares string ids or `{id, version?, config?}` entries matching registered compatible plugins
- **THEN** the kernel resolves those plugins and accepts the declarations

#### Scenario: Unknown or invalid plugin declarations

- **WHEN** a model declares malformed entries, duplicate/unknown ids, invalid version constraints, or an incompatible kernel requirement
- **THEN** validation fails with path-scoped plugin diagnostics at `plugins` or `plugins.<index>...`

### Requirement: Preset, dependency ordering, and lock metadata

The kernel MUST expand preset `includes` and `requires` dependencies transitively,
order plugins deterministically with dependencies before dependents, reject include/
dependency cycles, and compute a deterministic lock hash from resolved plugin ids,
versions, and canonical config values. The kernel MUST NOT register standard or
implicit plugins; only explicitly registered manifests are resolvable.

#### Scenario: Preset expands deterministically

- **WHEN** a model enables a registered preset/manifest with includes and dependencies
- **THEN** resolution includes dependencies before dependents deterministically and yields a stable lock hash across repeated/equivalent models

#### Scenario: Unknown dependency or cycle rejected

- **WHEN** registered plugin manifests form an include/dependency cycle or reference a missing plugin
- **THEN** resolution reports a path-scoped `DADL_INVALID_PLUGIN` diagnostic instead of silently omitting plugins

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

The CLI SHALL provide `dadl plugins [--model <path>] [--format human|json]` and a global
repeatable `--plugin-dir <dir>` adding external manifests/artifacts to the registry for
plugin-aware commands. Without a model it MUST list manifests (including
permissions/integrity); with a model it MUST resolve/print plugins and lock hash,
failing non-zero with diagnostics on errors.

#### Scenario: List plugins and resolve model lock

- **WHEN** a user runs `dadl plugins` and `dadl plugins --model examples/issue-tracker/dadl.yaml` in human or JSON format
- **THEN** the registry listing or resolved lock metadata is emitted with the expected deterministic hash and non-zero failure on unknown plugin declarations

#### Scenario: External plugin directory is listed and validated

- **WHEN** `dadl plugins --plugin-dir <dir>` runs against a directory of external manifests
- **THEN** valid external plugins appear alongside standard plugins and invalid packages fail diagnostics before command work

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

The kernel SHALL load external JSON plugin manifests from a directory: metadata plus
optional `permissions` (`filesystem`, `network`, `environment`), required safe relative
`.wasm` `entry`, and required `sha256:<64 hex>` `integrity`. Loading MUST reject unknown
fields, invalid permissions/entries, missing artifacts, and digest mismatches with
`DADL_INVALID_PLUGIN` at external manifest paths, and include canonical
permissions/integrity in lock lines/hash.

#### Scenario: External plugin package loads and resolves

- **WHEN** `--plugin-dir` contains a valid manifest and matching `.wasm` artifact and the model enables its plugin id
- **THEN** `dadl plugins`/`check` resolve the external plugin, list its capabilities/permissions, and lock lines include its integrity digest

#### Scenario: Invalid or tampered external package rejected

- **WHEN** an external manifest has unknown keys, invalid permission entries, unsafe/missing entry, malformed integrity, or a digest mismatch
- **THEN** loading fails with `DADL_INVALID_PLUGIN` diagnostics at the offending external manifest path and commands exit non-zero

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
