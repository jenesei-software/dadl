## ADDED Requirements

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
