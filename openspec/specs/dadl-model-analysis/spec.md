# dadl-model-analysis Specification

## Purpose

Define normalization of a DADL document into a typed Application Model, reference
resolution, semantic validation rules, and a deterministic path-scoped diagnostic
contract.

## Requirements

### Requirement: Typed normalized Application Model

The loader MUST transform every accepted document into a typed Application Model
independent of whether the source was YAML or JSON. The normalized model MUST
materialize default values (`required: false`, `unique: false`), preserve enum value
order, and expose deterministic entity and field ordering suitable for canonical JSON
serialization.

#### Scenario: Defaults are materialized

- **WHEN** a field omits `required` and `unique`
- **THEN** the normalized model contains `required: false` and `unique: false` for that field

#### Scenario: Equivalent inputs produce the same model

- **WHEN** semantically equivalent YAML and JSON documents are normalized
- **THEN** their normalized Application Models serialize to identical canonical JSON

### Requirement: Reference resolution and semantic validation

Semantic analysis MUST resolve every reference `target` to a declared entity, MUST
reject unknown targets, MUST validate enum defaults against the field's `values`, and
MUST reject duplicate entity or field declarations. All independent semantic errors in a
document MUST be collected in one run rather than stopping at the first error.

#### Scenario: Unknown reference target

- **WHEN** a reference field targets an entity that is not declared in `entities`
- **THEN** validation reports an error at `entities.<entity>.fields.<field>.target`

#### Scenario: Multiple semantic errors are collected

- **WHEN** a document contains several independent invalid references and invalid defaults
- **THEN** validation reports a diagnostic for every independent error in one result

### Requirement: Path-scoped diagnostic contract

Every diagnostic MUST include a severity, a stable machine-readable code, a
document path, and a human-readable message. Document paths MUST use dot notation for
mappings and numeric segments for array indexes. Diagnostics MUST be ordered
deterministically by document path and code.

#### Scenario: Diagnostic shape and ordering

- **WHEN** validation produces diagnostics for multiple locations
- **THEN** each diagnostic contains `severity`, `code`, `path`, and `message`, and the diagnostics are returned in deterministic path/code order
