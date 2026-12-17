## Goal

Add declarative computed fields to DADL: author them in `dadl.yaml`/JSON, validate
their expressions and dependency cycles during analysis, expose them in the normalized
Application Model, and enforce the v1 storage policy (virtual, no physical columns,
not filterable/sortable) in the schema planner and storage adapters.

## Context

`dadl-expressions` and `dadl-dependencies` are implemented as standalone engines, and
`docs/data-engine.md` §8 defines the v1 computed-field storage policy (virtual by
default, no filter/sort/pagination, no implicit materialization). However, DADL has no
syntax to declare computed fields, the Application Model cannot represent them, and
schema planner/adapters currently treat every field as stored.

This change wires computed fields into the language/model/analyzer and enforces their
virtual storage boundary. Runtime evaluation of computed values on records and
materialization remain follow-up changes.

## In scope / out of scope

### In scope

- Language syntax: a field may declare `computed: "<expression>"` together with a
  required scalar `type` (`string`, `email`, `text`, `integer`, `decimal`, `boolean`,
  `date`, `datetime`; `enum` and `reference` are rejected) and optional `id`.
  `required`, `unique`, `values`, `target`, and `default` are rejected on computed
  fields; computed fields have no physical storage constraints.
- Expressions compile against an entity-scoped type environment: same-entity fields
  (including other computed fields) are root variables; reference fields expose nested
  object types up to cycle guard. Expression result type MUST match declared field type.
- Dependency cycles between computed fields within an entity are rejected at analysis
  time using `dadl-dependencies`; expression/type/cycle diagnostics with paths.
- `dadl-model`: `FieldModel.computed: Option<String>` (canonical JSON includes
  `computed` only for computed fields; backward compatible for stored fields).
- Analyzer/model/CLI tests and `examples/computed-fields/dadl.yaml` + `.json`.
- Schema planner ignores computed fields (no DDL columns, no renames/add/drop for
  computed-only changes; stored<->computed transition drops/adds physical column);
  PostgreSQL/in-memory DDL and `_dadl.schema_objects` skip computed fields.
- CRUD/default/constraint/reference handling ignores computed fields; queries reject
  filter/sort on computed fields with `InvalidQuery` in both adapters (v1 policy).
- Docs update: `docs/language.md`, `docs/diagnostics.md`, `docs/data-engine.md`,
  `README.md` example link if needed.

### Out of scope

- Evaluating computed fields into records on read/write or returning computed values in
  Data Engine `Record`s (runtime integration follow-up).
- Materializing computed fields into physical columns, dependency-driven invalidation
  of stored values, or query pushdown/filtering/sorting on computed fields.
- Cross-entity computed field dependency graph edges (nested reference paths are
  external inputs for cycle detection in this slice).
- DADL custom functions, temporal expression functions, permissions, workflows, HTTP
  API, UI Runtime.

## Acceptance criteria

- [ ] Entities accept computed fields with scalar `type` + `computed` expression + optional `id`; invalid combinations/constraints are rejected with path-scoped diagnostics.
- [ ] Analyzer compiles each computed expression against entity field/reference types and rejects unknown paths, type mismatches, invalid syntax, and expression result type mismatches with `DADL_INVALID_EXPRESSION`.
- [ ] Analyzer rejects dependency cycles between computed fields in an entity with `DADL_DEPENDENCY_CYCLE`.
- [ ] Valid computed fields are normalized into `ApplicationModel` with `computed: Some(expression)` and canonical JSON; YAML/JSON forms normalize identically.
- [ ] Schema planner and both adapters create no physical column/FK/schema_objects entry for computed fields; queries filtering/sorting on computed fields return `InvalidQuery`; CRUD ignores computed fields in required/type/default/unique/FK validation.
- [ ] Stored<->computed field transition is handled as drop/add physical column by planner/adapters.
- [ ] `examples/computed-fields/dadl.yaml` and `.json` validate and print identical models; CLI tests cover computed field output.
- [ ] Tests cover language/analyzer/planner/adapters/PG; all existing workspace tests remain green.
- [ ] Docs (`docs/language.md`, `docs/diagnostics.md`, `docs/data-engine.md`) reflect computed field syntax, diagnostics, and virtual storage policy.
- [ ] SDD checks and workspace fmt/clippy/tests pass.

## Capabilities

### New Capabilities

- `dadl-computed-fields`: Language authoring, model representation, analyzer expression
  compilation/type validation, and dependency-cycle detection for computed fields.
- `dadl-computed-field-storage`: v1 virtual computed-field storage/query policy in the
  schema planner and memory/PostgreSQL adapters.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- Computed field type is declared explicitly and must be scalar; expression result type
  must equal it (`email`/`text` map to expression String; date/datetime map to
  Date/DateTime).
- Same-entity root field names are expression variables; nested reference paths are
  type-checked via reference target entity fields with cycle guard, but cross-entity
  computed dependencies are external inputs (not graph edges) in this slice.
- Data Engine records contain stored fields only; computing and attaching computed
  values to read results is deferred to runtime integration.
