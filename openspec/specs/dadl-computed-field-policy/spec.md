# dadl-computed-field-policy Specification

## Purpose

Define the Data Engine boundary for computed fields so storage keeps computed values
virtual in the first version and never silently materializes or mis-paginates them.

## Requirements

### Requirement: Computed fields are virtual by default

Computed fields MUST NOT create physical columns during schema mapping by default. The
Data Engine stores only declared non-computed fields plus reserved platform columns;
Expression Engine evaluation and Dependency Engine invalidation are separate components.

#### Scenario: Computed field adds no column

- **WHEN** an Application Model declares a computed field
- **THEN** its generated schema contains no physical column for that field

### Requirement: No implicit materialization

The Data Engine MUST NOT implicitly cache or materialize computed values. A future
stored/materialized computed field MUST be an explicit model declaration that creates a
physical column and defines dependency-driven invalidation, and MUST follow explicit
migration rules. Until then, materialization is unsupported.

#### Scenario: Materialization requires explicit design

- **WHEN** a caller requests or the model implies making a computed field stored
- **THEN** the Data Engine requires an explicit materialized field declaration and migration, otherwise returns `UnsupportedCapability`

### Requirement: Computed field filter and sort pushdown

Storage adapters SHALL allow filtering and sorting on declared computed fields by
evaluating computed expressions in the query engine (PostgreSQL SQL translation or
in-memory dependency evaluation) before pagination and total computation. Computed
fields MUST remain virtual and non-writable; invalid literals or unknown fields MUST
return `InvalidQuery` without mis-paginating results.

#### Scenario: Computed filters and sorts are pushed down

- **WHEN** a query filters or sorts by a declared computed field
- **THEN** storage evaluates the computed expression before pagination and returns correct matching totals and items

#### Scenario: Computed query validation and virtual storage

- **WHEN** a computed query uses a wrong-typed literal, unknown field, or attempts a computed write
- **THEN** storage/API rejects it with `InvalidQuery` or `SchemaConflict` while no physical computed column is created or written
