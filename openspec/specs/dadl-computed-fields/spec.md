# dadl-computed-fields Specification

## Purpose

Define DADL computed-field authoring syntax, normalized model representation, analyzer
expression compilation/type validation, and dependency-cycle diagnostics.

## Requirements

### Requirement: Computed field syntax and validation

A field mapping MAY declare `computed` with a non-empty expression string. Computed
fields MUST declare a scalar `type` (`string`, `email`, `text`, `integer`, `decimal`,
`boolean`, `date`, `datetime`) and MAY declare `id`. Computed fields MUST reject
`enum`/`reference` types and MUST reject `required`, `unique`, `values`, `target`, and
`default` properties with path-scoped diagnostics.

#### Scenario: Valid computed field

- **WHEN** a field declares a scalar `type`, `computed` expression, and optional `id`
- **THEN** the field is accepted and represented with `computed` expression in the normalized model

#### Scenario: Invalid computed field declaration

- **WHEN** a computed field uses `enum`/`reference` type, omits `computed`, uses non-string/empty `computed`, or declares `required`/`unique`/`values`/`target`/`default`
- **THEN** validation fails with a path-scoped diagnostic at the field or offending property

### Requirement: Expression compilation and type checking

Analyzer SHALL compile each computed expression with `dadl-expressions` against an
entity-scoped `TypeEnvironment` containing same-entity fields (including computed
fields) and nested reference object types. Expression syntax/type errors MUST produce
`DADL_INVALID_EXPRESSION` at the field's `computed` path. The expression result type
MUST match the declared computed field type (`email`/`text` map to String); mismatch
MUST produce `DADL_INVALID_EXPRESSION`.

#### Scenario: Computed expressions compile and match types

- **WHEN** computed expressions reference valid same-entity fields/computed fields and nested reference fields with matching result types
- **THEN** analysis succeeds and the model carries all computed expressions

#### Scenario: Invalid expression or type mismatch is rejected

- **WHEN** an expression has invalid syntax, unknown path, invalid operator, or result type incompatible with declared type
- **THEN** analysis fails with `DADL_INVALID_EXPRESSION` at `entities.<entity>.fields.<field>.computed`

### Requirement: Computed dependency cycle detection

Analyzer SHALL build a dependency graph per entity from compiled computed expressions
using `dadl-dependencies`. Dependency cycles between computed fields (including self
references) MUST fail analysis with `DADL_DEPENDENCY_CYCLE` identifying the cycle.
Computed fields referenced across nested entity paths are external inputs, not
in-entity graph edges.

#### Scenario: Computed cycle is rejected

- **WHEN** computed fields in one entity depend on each other cyclically or self-reference
- **THEN** analysis fails with `DADL_DEPENDENCY_CYCLE` and a cycle path

#### Scenario: Acyclic computed dependencies are accepted

- **WHEN** computed fields form a DAG referencing base/computed fields
- **THEN** analysis succeeds and the computed fields are normalized with deterministic ids/expressions
