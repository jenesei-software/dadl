# dadl-dev-api Specification

## Purpose

Define local runtime HTTP developer API endpoints exposing model check/inspection,
computed dependency graphs, expression evaluation, and embedded templates for DADL
Studio and local tooling.

## Requirements

### Requirement: Dev check and template endpoints

Runtime SHALL expose local `POST /api/dev/check` `{source, format?}` returning
`{valid, diagnostics, model, inspect}` and `GET /api/dev/templates` returning
`{templates: [{name, description, source}]}`. Check MUST run analyzer plus devtools
inspection; invalid models return `valid:false`, diagnostics, null model/inspect.
Malformed JSON/body or unknown format MUST return 400 errors (`INVALID_JSON`,
`INVALID_BODY`, `INVALID_FORMAT`).

#### Scenario: Check valid and invalid documents

- **WHEN** a client posts a valid or invalid YAML/JSON source to `/api/dev/check`
- **THEN** a valid model returns model + inspection summary and an invalid model returns diagnostics with null model/inspect

#### Scenario: Templates and malformed requests

- **WHEN** a client requests `/api/dev/templates` or sends malformed JSON/format to a dev endpoint
- **THEN** templates list embedded names/descriptions/sources and malformed requests return structured 400 errors

### Requirement: Dev graph and expression evaluation endpoints

Runtime SHALL expose `POST /api/dev/graph` with `{source, format?}` returning
`{valid, diagnostics, graph}` (graph only when model valid) and `POST /api/dev/eval`
with `{source, format?, entity, expression, context?}` returning
`{valid, diagnostics, result, error}`. Invalid models MUST return diagnostics without
evaluation; valid models MUST evaluate via devtools and report result or tool error
codes.

#### Scenario: Graph report from dev endpoint

- **WHEN** a client posts a valid model with computed chains to `/api/dev/graph`
- **THEN** the response contains per-entity nodes, dependencies, external inputs, and evaluation order

#### Scenario: Evaluation success and tool error

- **WHEN** a client posts an evaluation request for a valid model with an expression/context
- **THEN** success returns result type/references/value and evaluation/tool failures return `valid:false` with structured `error` and unchanged diagnostics behavior

### Requirement: Dev endpoint request errors

Dev endpoints MUST validate required request fields (`source`, `entity`,
`expression`) and return structured JSON error envelopes with status 400 for bad
requests. Endpoints MUST be independent of the active model permissions/actor header
so Studio can validate models before loading them into a runtime.

#### Scenario: Missing required fields rejected

- **WHEN** a client omits `source`, `entity`, or `expression` or sends wrong JSON types
- **THEN** the endpoint returns 400 with `{error:{code,message}}`

#### Scenario: No actor header required

- **WHEN** a permissions-enabled runtime receives valid dev endpoint requests without `X-DADL-Actor`
- **THEN** the dev endpoint responds normally without 401/403

### Requirement: Dev migration preview endpoint

Runtime SHALL expose `POST /api/dev/migrate/preview` with `{source, format?,
backfills?}` returning `{valid, diagnostics, up_to_date, active_version, migrations,
plan}`. Preview MUST NOT mutate storage and MUST report up-to-date or a deterministic
plan against active storage with JSON scalar backfills.

#### Scenario: Preview a backfill migration

- **WHEN** a client previews a changed model adding a required field with a backfill value
- **THEN** preview returns a deterministic plan with the fill_with transformation without mutating runtime model/storage

### Requirement: Dev migration apply endpoint

Runtime SHALL expose `POST /api/dev/migrate/apply` with `{source, format?,
backfills?, allow_destructive?}` returning preview fields plus `{applied, migration}`.
Apply MUST enforce app-id match, required plugins, and destructive opt-in, apply via
storage, swap model/computed snapshots, and return 400 errors for invalid requests.

#### Scenario: Apply backfill and safety guards

- **WHEN** a client applies a matching changed model with backfill or destructive changes or a mismatched app id
- **THEN** valid apply updates active version/model and returns the migration record, destructive requires opt-in without mutation, matching content is a no-op, and app mismatch returns 400

### Requirement: Dev completion endpoint

Runtime SHALL expose `POST /api/dev/complete` with `{source, format?, line, column}`
returning `{valid, diagnostics, completions}` where completions include model
keywords, expression functions, model entities/fields filtered by the token prefix,
and nested reference paths resolved through target entities; invalid models still
return diagnostics with generic/function suggestions.

#### Scenario: Context-aware completion suggestions

- **WHEN** clients request completion inside an entity expression prefix or after a reference field path (for example `owner.`) versus an invalid model
- **THEN** the endpoint returns matching current-entity fields/functions or target-entity path completions, and invalid models return diagnostics without failing the request

### Requirement: Dev computed-field trace endpoint

Runtime SHALL expose `POST /api/dev/trace` with `{source, format?, entity, context?}`
returning `{valid, diagnostics, trace, error}`. For valid models `trace` MUST contain
ordered computed-field evaluation steps (`field`, `expression`, `dependencies`,
`external_inputs`, `value` or `error`, and 1-based source `line` when detectable) and
computed values map; execution failures stop at the failing step; missing entity or
invalid context returns `valid:false` with structured `DADL_*` error.

#### Scenario: Trace computed fields and report evaluation errors

- **WHEN** clients trace computed fields with valid typed context or with an evaluation/context error
- **THEN** the valid trace returns dependency-ordered steps with values and source lines, while context/entity/evaluation errors return structured ToolError details without panics
