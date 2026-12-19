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
versions, and canonical config values. The standard registry MUST include descriptors
for `@dadl/plugin-data-core`, `@dadl/plugin-permissions`, `@dadl/plugin-workflows`,
`@dadl/plugin-views`, and preset `@dadl/preset-app`.

#### Scenario: Preset expands deterministically

- **WHEN** a model enables `@dadl/preset-app`
- **THEN** resolution includes the four standard capability plugins in deterministic dependency order and yields a stable lock hash across repeated/equivalent models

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

The CLI SHALL provide `dadl plugins [--model <path>] [--format human|json]`. Without a
model it MUST list registered plugin manifests and sections; with a model it MUST resolve
the model's plugins and print resolved plugin ids/versions and the deterministic lock
hash, failing non-zero with diagnostics on resolution errors.

#### Scenario: List plugins and resolve model lock

- **WHEN** a user runs `dadl plugins` and `dadl plugins --model examples/issue-tracker/dadl.yaml` in human or JSON format
- **THEN** the registry listing or resolved lock metadata is emitted with the expected deterministic hash and non-zero failure on unknown plugin declarations
