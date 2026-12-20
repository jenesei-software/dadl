# dadl-studio Specification

## Purpose

Define DADL Studio: a React + TypeScript editor over the runtime dev API providing
template/file loading, live validation, diagnostics, model inspection, dependency
graph viewing, and expression debugging.

## Requirements

### Requirement: Studio editor and live validation

Studio SHALL load embedded templates from `/api/dev/templates`, allow selecting and
loading a template, open YAML/JSON files, edit model source in a textarea, and
debounce `POST /api/dev/check` on source/format changes. It MUST display valid/invalid
status, diagnostics (code/path/message), and an inspector from the check response
listing entities/fields (types/constraints/computed), permissions, workflows, and
views.

#### Scenario: Template loads and validates

- **WHEN** Studio starts and fetches templates
- **THEN** the default template source is loaded into the editor, validated, and inspector/status show valid model details

#### Scenario: Invalid model shows diagnostics

- **WHEN** the editor source fails validation
- **THEN** Studio shows invalid status and each diagnostic's path/code/message and clears graph/inspector for the invalid model

### Requirement: Dependency graph viewer and expression debugger

Studio SHALL fetch `POST /api/dev/graph` for valid source and render each entity's
computed dependency graph (nodes, dependency edges, external inputs, evaluation order)
as a visual SVG plus accessible list. It SHALL provide an expression debugger with
entity select, expression input, JSON context textarea, and evaluate action calling
`POST /api/dev/eval`, displaying result value/type/references or structured errors;
invalid context JSON MUST be reported client-side before evaluation.

#### Scenario: Graph renders computed dependencies

- **WHEN** the current model is valid and contains computed fields
- **THEN** Studio renders entity graph nodes/edges and accessible evaluation order/dependency text

#### Scenario: Expression debugger evaluates and reports errors

- **WHEN** a user selects an entity, enters an expression/context, and evaluates
- **THEN** Studio displays result value/type/references or tool error codes, and rejects invalid context JSON locally

### Requirement: Studio development and production hosting

`apps/studio` SHALL build with TypeScript + Vite via `pnpm --dir apps/studio build`
and run under Vite dev server with `/api` and `/health` proxied to
`http://127.0.0.1:3000`; its production `dist` MUST be servable same-origin through
`dadl-runtime --web-dir apps/studio/dist`. Root pnpm scripts `studio:dev`,
`studio:build`, `studio:test` MUST invoke the app commands.

#### Scenario: Studio tests and production build

- **WHEN** `pnpm --dir apps/studio test` and `pnpm --dir apps/studio build` run
- **THEN** Vitest component tests pass and `tsc --noEmit && vite build` emits `dist/index.html` with assets

#### Scenario: Studio dev proxy and static hosting

- **WHEN** Studio runs in dev mode or is served from `dadl-runtime --web-dir apps/studio/dist`
- **THEN** API calls reach runtime endpoints via the proxy or same-origin hosting respectively

### Requirement: Studio interactive schema migration panel

Studio SHALL provide a Schema migrations panel with backfill JSON input,
allow-destructive checkbox, and Preview migration/Apply migration actions calling
`/api/dev/migrate/preview|apply`. It MUST validate backfill JSON locally, show
up-to-date or plan version/hash/changes with destructive warnings, and disable Apply
until a matching preview exists plus destructive opt-in when needed.

#### Scenario: Studio previews and applies a migration

- **WHEN** a user previews a changed model with backfill JSON and then applies it with destructive opt-in when required
- **THEN** Studio shows the plan changes/hash, sends matching source/format/backfills/allow_destructive payloads, and reports applied/up-to-date status and migration details

#### Scenario: Studio rejects invalid backfill JSON locally

- **WHEN** the backfill input is malformed JSON or not an object
- **THEN** Studio shows a local validation error without calling migration endpoints
