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

### Requirement: Studio multi-file workspace

Studio SHALL manage multiple open model files with tab switching, new file, rename,
close, and multi-file open; each file tracks name, YAML/JSON format, source, and dirty
state. Loading templates opens/updates a workspace file; validation, inspector, graph,
eval, and migration operate on the active file; workspace source/metadata persists in
localStorage and restores on reload.

#### Scenario: Open multiple files, edit, switch, and persist workspace

- **WHEN** a user opens multiple YAML/JSON files, creates/renames/closes tabs, edits sources, and reloads Studio
- **THEN** each tab keeps its own source/format/dirty state, the active file drives validation/inspector/eval, and workspace contents restore from localStorage

### Requirement: Studio save-to-disk

Studio SHALL provide Save file: when a File System Access handle exists (or
`showSaveFilePicker` is available), write source through `createWritable()` and mark the
file clean; otherwise download a Blob with the file name and mark clean. User
cancellation MUST be ignored and write/save errors MUST surface in the error banner.

#### Scenario: Save writes through handle or fallback download

- **WHEN** a user saves a dirty file with a mocked file handle/picker versus without File System Access support
- **THEN** the handle receives the file source and the file becomes clean, or a download with the file name is triggered and marked clean, while cancelled pickers leave state unchanged

### Requirement: Studio editor autocomplete and breakpoints

Studio SHALL render the model source in an editor with a line-number gutter where
clicking a line toggles a per-file breakpoint. It MUST provide autocomplete via a
**Complete suggestions** control and Ctrl+Space calling `/api/dev/complete`, show a
listbox of suggestions, support arrow/Enter/Tab/Escape keys and click insertion
replacing the current identifier/path token.

#### Scenario: Autocomplete inserts suggestions and breakpoints toggle

- **WHEN** a user requests suggestions at a partial token and selects a suggestion, or toggles gutter breakpoint lines
- **THEN** the suggestion replaces the partial token in the active file source, and breakpoint state toggles per line/file and persists in the workspace

### Requirement: Studio breakpoint debugger panel

Studio SHALL provide a Breakpoint debugger panel with entity select, context JSON
input, and Start debug calling `/api/dev/trace`; invalid context JSON MUST fail locally.
The debugger MUST pause at the first trace step whose line has an active breakpoint,
display current field/expression/value/dependencies/computed values and executed step
list, and provide Step, Continue (next breakpoint or completion), and Stop controls;
traces without breakpoint hits report completion with all steps.

#### Scenario: Pause at breakpoint and continue/step

- **WHEN** a user sets a breakpoint on a computed-field line and starts debugging with valid context
- **THEN** the panel pauses at that step with its details, Step advances one step, Continue advances to the next breakpoint or completion, Stop clears the session, and trace errors/invalid context render safely
