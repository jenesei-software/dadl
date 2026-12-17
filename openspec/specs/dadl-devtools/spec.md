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
