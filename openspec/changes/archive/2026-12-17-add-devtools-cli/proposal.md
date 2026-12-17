## Goal

Deliver the CLI/library half of Stage 9 Developer Experience: `dadl inspect` (model
inspector), `dadl graph` (computed dependency graph viewer), `dadl eval` (expression
debugger), and `dadl init` (project templates), backed by a reusable
`dadl-devtools` crate shared with the upcoming Studio API.

## Context

`dadl check` validates models with human/JSON output and `--print-model`. Stage 9 of
`docs/concept.md` calls for CLI tooling, templates, model inspector, dependency graph
viewer, expression debugger, documentation, and Studio. This change adds the
developer-focused CLI commands and reusable devtools library/templates. Studio and
HTTP dev endpoints follow in the next sequential change.

## In scope / out of scope

### In scope

- New crate `crates/dadl-devtools` with:
  - `inspect_model(&ApplicationModel)` -> serializable `InspectReport` (application,
    entities/fields/types/constraints/computed, permissions policies, workflows, views
    summary).
  - `dependency_graph(&ApplicationModel)` -> serializable `GraphReport` per entity
    with computed nodes, expressions, internal dependencies, external inputs, and
    evaluation order (uses analyzer type environment + dependency graph).
  - `evaluate_expression(&ApplicationModel, entity, expression, context_json)` ->
    `EvalReport` (result JSON, type label, references) supporting typed context
    conversion (decimal/date/datetime/null reference-shape fallback) and structured
    errors for unknown entity, compile errors, invalid context, and eval errors.
  - embedded templates `blank` and `issue-tracker` (root `templates/` files).
- Analyzer public helper `entity_type_environment(model, entity)` reused by devtools.
- CLI commands in `dadl`:
  - `dadl inspect <path> [--format human|json]`;
  - `dadl graph <path> [--format human|json|mermaid]`;
  - `dadl eval <path> --entity <entity> --expression <expr> [--context <json>]
    [--format human|json]`;
  - `dadl init <dir> [--template blank|issue-tracker]` (creates dir/`dadl.yaml`, never
    overwrites existing file, exit 1 on errors, valid model output).
- Tests for devtools/CLI commands and templates; docs `docs/devtools.md`; README
  command examples/links.

### Out of scope

- HTTP dev endpoints and DADL Studio React editor (next `add-studio` change).
- Runtime hot reload/file watching; frontend dev servers/hot reload are covered by
  Vite in the web/studio apps.
- Interactive TUI/debugger stepping, breakpoints, or editing files from Studio.

## Acceptance criteria

- [ ] `dadl inspect` prints human summary and JSON inspection report for valid models;
  invalid models report diagnostics with exit 1.
- [ ] `dadl graph` prints human/JSON/Mermaid computed dependency graphs with
  evaluation order/dependencies/external inputs.
- [ ] `dadl eval` compiles/evaluates expressions against an entity environment with
  typed context; success reports type/references/value and failures exit 1 with
  structured/human errors.
- [ ] `dadl init` writes valid `blank`/`issue-tracker` `dadl.yaml` templates and
  refuses to overwrite existing output.
- [ ] Docs/README updated; workspace/frontend/CLI tests and SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-devtools`: model inspection, dependency graph, expression debugger, and
  project template tooling in the devtools library and CLI.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- Templates live under root `templates/<name>/dadl.yaml` and are embedded into
  `dadl-devtools` with `include_str!`.
- `dadl eval` context is a JSON object keyed by entity fields; missing fields default
  to null shapes; reference fields accept object/null (UUID strings not resolved).
- Graph Mermaid output uses computed dependency edges; external inputs appear as
  reference lists in human/JSON reports.
- Frontend dev servers (`pnpm web:dev`, `pnpm studio:dev` later) provide hot reload;
  this change covers CLI developer tooling and templates.
