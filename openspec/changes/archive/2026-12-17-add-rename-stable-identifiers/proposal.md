## Goal

Add optional explicit rename-stable identifiers to DADL entities and fields so that
renaming an entity or field while preserving its `id` keeps the logical identity used
by the Application Model and storage metadata (`_dadl.schema_objects`) instead of
turning the rename into destructive drop/add. Existing documents without explicit ids
remain valid and keep their current deterministic name-derived ids.

## Context

`docs/data-engine.md` §6 and the archived Data Engine changes identified a gap:
MVP identifiers are derived from names (`entity:<name>`, `field:<entity>.<field>`), so
renaming a schema object changes its logical id and forces destructive classification.
The design documented explicit rename-stable identifiers as the required follow-up
language change.

This change implements that language/Application Model capability. Schema planner
diff/rename execution remains a separate follow-up; this change ensures the model
carries stable ids that schema state and future planner can use.

## In scope / out of scope

### In scope

- Optional `id` string property on entity definitions and field definitions, allowed
  alongside existing properties without breaking documents that omit it.
- Explicit id format `^[a-z][a-z0-9_-]*$`, normalized into `entity:<id>` and
  `field:<id>` model identifiers.
- Backward-compatible derived ids when `id` is omitted (`entity:<name>`,
  `field:<entity>.<field>` preserved exactly).
- Uniqueness validation of normalized entity ids and normalized field ids across
  explicit and derived identifiers, with path-scoped diagnostics.
- Unknown-property allowlists updated to accept `id` on entities and fields.
- Language reference, diagnostic codes documentation, and data-engine status note
  updated.
- Example with explicit stable ids and analyzer/CLI tests including rename semantics
  (same explicit id with changed physical names keeps same logical id).

### Out of scope

- Schema planner diff/rename execution in `dadl-data`/`dadl-data-postgres` (rename
  preservation is enabled in model/state identity, but automatic rename planning is a
  follow-up).
- Physical table/column renaming or migration of existing renamed objects.
- Changing existing derived id formats for documents without explicit ids.
- Application-level id changes or id on application metadata (existing
  `application.id` unchanged).
- Computed fields, permissions, workflows, HTTP API/UI.

## Acceptance criteria

- [ ] Entities and fields accept optional `id` strings matching `^[a-z][a-z0-9_-]*$`.
- [ ] Normalized model uses `entity:<explicit_id>` / `field:<explicit_id>` when `id` is present, and keeps `entity:<name>` / `field:<entity>.<field>` when absent.
- [ ] Invalid id type/format fails with path-scoped diagnostics (`entities.<e>.id`, `entities.<e>.fields.<f>.id`).
- [ ] Duplicate normalized entity ids and duplicate normalized field ids are rejected with a path-scoped diagnostic.
- [ ] Renaming an entity/field in input while keeping its explicit `id` yields the same normalized `EntityModel.id`/`FieldModel.id` (tested).
- [ ] YAML and JSON forms with explicit ids normalize identically; `dadl check`/`--print-model` expose explicit ids.
- [ ] Existing language/model tests and CLI tests remain green (documents without ids unchanged).
- [ ] `docs/language.md`, `docs/diagnostics.md`, and `docs/data-engine.md` reflect explicit stable identifiers; example `examples/stable-ids/dadl.yaml` validates.
- [ ] SDD checks and workspace tests/clippy/fmt pass.

## Capabilities

### New Capabilities

<!-- None: this change modifies dadl-language behavior. -->

### Modified Capabilities

- `dadl-language`: Allow optional explicit stable `id` on entities/fields with format,
  normalization, uniqueness, backward-compatible derivation, and rename-stable model
  identity rules.

## Assumptions

- Explicit id is an authoring-level stable key (`id: issue` -> model id
  `entity:issue`); physical table/column names still follow entity/field names.
- Existing documents without `id` remain valid and produce byte-identical normalized
  models to the previous version.
- Automatic rename execution in the PostgreSQL adapter remains a follow-up planner
  change; this change only makes stable ids available in the language and model.
