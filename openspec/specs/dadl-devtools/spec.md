# dadl-devtools Specification

## Purpose

Define DADL developer tooling: model inspection, computed dependency graph viewing,
expression debugging, and project templates through the `dadl-devtools` library and
`dadl` CLI commands.

## Requirements

### Requirement: Model inspection and dependency graph commands

The CLI SHALL provide `dadl inspect <path>` and `dadl graph <path>` accepting YAML/JSON
models with `--format human` (default) and `json`; `graph` also supports `mermaid`.
`inspect` MUST summarize application metadata, entities/fields/types/constraints,
computed fields, permissions, workflows, and views. `graph` MUST report computed
field expressions, internal dependencies, external inputs, and deterministic
evaluation order per entity. Invalid models MUST report diagnostics and exit `1`.

#### Scenario: Inspect valid model in human and JSON formats

- **WHEN** `dadl inspect` runs on a valid model
- **THEN** human output summarizes entities/computed/permissions/workflows/views and JSON output contains the structured inspection report

#### Scenario: Graph model computed dependencies

- **WHEN** `dadl graph` runs on a model with computed chains in human, JSON, or Mermaid format
- **THEN** output shows computed nodes, dependency edges/order and external inputs for each entity

### Requirement: Expression debugger command

The CLI SHALL provide `dadl eval <path> --entity <entity> --expression <expr>` with
optional `--context <json>` (default `{}`) and `--format human|json`. It MUST compile
the expression in the entity type environment, evaluate it with typed context values,
and report result JSON, type, and referenced paths. Invalid model/entity, context JSON
errors, compile errors, or evaluation errors MUST exit `1` with human or structured
JSON errors.

#### Scenario: Evaluate expression with context

- **WHEN** `dadl eval` runs a valid expression with typed JSON context
- **THEN** it prints the evaluated value, result type, and references and exits `0`

#### Scenario: Expression or context error

- **WHEN** the entity is unknown, context JSON is invalid, or the expression fails compile/evaluation
- **THEN** the command reports a structured or human error and exits `1`

### Requirement: Project template initialization

The CLI SHALL provide `dadl init <dir> [--template blank|issue-tracker]` (default
`blank`). It MUST create the directory if absent and write a valid `dadl.yaml` template
(`blank` minimal model or `issue-tracker` full example) without overwriting an
existing target file; filesystem/existing-target errors MUST exit `1`.

#### Scenario: Initialize blank and issue-tracker projects

- **WHEN** `dadl init <dir> --template blank|issue-tracker` runs for a new directory
- **THEN** `dadl.yaml` is created and passes `dadl check`

#### Scenario: Refuse to overwrite existing project

- **WHEN** `dadl init` targets a directory where `dadl.yaml` already exists
- **THEN** the command exits `1` and leaves the existing file unchanged

### Requirement: Plugin scaffolding and authoring commands

The CLI SHALL provide `dadl plugin init <dir> [--id <id>]` and `dadl plugin build <dir>`.
Init MUST write a complete external WASM scaffold with compatible platform/ABI contract
fields and matching integrity, refusing overwrites. Build MUST compile `plugin.wat`,
write the artifact, refresh manifest `integrity`, and fail non-zero on invalid inputs.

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

### Requirement: Schema migration preview and apply CLI

The CLI SHALL provide `dadl migrate <model>` with `--database-url`, `--app-id`,
`--dry-run`, `--allow-destructive`, repeatable `--backfill entity.field=value`,
`--format human|json`, and database pool/TLS options. It MUST plan against the active
PostgreSQL model, report no-op for identical content, emit plan changes/hash without
applying on dry-run, and apply with backfill/destructive options on normal runs,
returning non-zero on invalid input/connection/apply errors.

#### Scenario: Dry-run previews planned changes

- **WHEN** `dadl migrate model --dry-run` runs against a database with an active/different model
- **THEN** it prints the plan/changes and `applied: false`, leaving schema/migrations unchanged

#### Scenario: Apply and backfill update active model

- **WHEN** `dadl migrate model --backfill entity.field=value` runs for a changed model
- **THEN** the plan is applied with the fill value, migration history records it, and output reports applied status/hash/version

#### Scenario: Destructive and no-op safety

- **WHEN** a changed model requires destructive changes without `--allow-destructive`, or matches the active model
- **THEN** destructive apply exits non-zero without mutating, while identical content succeeds as up-to-date no-op
