## MODIFIED Requirements

### Requirement: Plugin scaffolding and authoring commands

The CLI SHALL provide `dadl plugin init <dir> [--id <id>]` and `dadl plugin build <dir>`.
Init MUST write a complete external WASM plugin scaffold (`manifest.json`, `plugin.wat`,
compiled `plugin.wasm`, `model.yaml`, `README.md`) with compatible platform/ABI
contract fields sourced from centralized kernel constants and matching integrity, and
refuse overwriting existing files. Build MUST compile `plugin.wat`, write the artifact,
and refresh manifest `integrity`; missing/invalid inputs MUST exit non-zero.

#### Scenario: Scaffold initializes a working external plugin

- **WHEN** `dadl plugin init <dir> --id @acme/demo` runs for a new directory
- **THEN** manifest/plugin.wat/plugin.wasm/model.yaml/README.md are written with matching SHA-256 integrity and `dadl plugins --plugin-dir <dir>` lists the plugin capabilities

#### Scenario: Scaffold plugin validates and renders through CLI

- **WHEN** `dadl check model.yaml --plugin-dir <dir>` and `dadl build model.yaml --out <out> --plugin-dir <dir>` run on a scaffold
- **THEN** check succeeds, build emits the component HTML/head assets, and resolved plugin lock includes the external integrity

#### Scenario: Plugin build refreshes artifact and integrity

- **WHEN** `dadl plugin build <dir>` runs after editing/replacing `plugin.wat` or clearing manifest integrity
- **THEN** `plugin.wasm` is recompiled, manifest `integrity` is refreshed to the matching digest, and reloading the plugin succeeds

#### Scenario: Scaffold errors preserve safety

- **WHEN** init targets existing scaffold files or build has missing/invalid `plugin.wat`/manifest
- **THEN** the command exits non-zero without overwriting existing files or leaving a mismatched manifest

#### Scenario: Scaffold manifest uses platform version contracts

- **WHEN** `dadl plugin init` writes `manifest.json`
- **THEN** `version`, `dadl`, `manifest_version`, and `abi` come from the centralized platform/kernel/ABI constants and match the current host compatibility
