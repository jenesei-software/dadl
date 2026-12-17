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

### Requirement: No filter or sort on computed fields in v1

The storage port MUST reject filters, sorting, and pagination predicates that target a
computed field with `InvalidQuery` or `UnsupportedCapability` in v1. Query correctness
MUST NOT depend on fetching rows and computing values after storage pagination.

#### Scenario: Computed predicate is rejected

- **WHEN** a query filters or sorts by a computed field
- **THEN** the port rejects the query with `InvalidQuery` or `UnsupportedCapability` instead of returning incorrect paginated results

### Requirement: No implicit materialization

The Data Engine MUST NOT implicitly cache or materialize computed values. A future
stored/materialized computed field MUST be an explicit model declaration that creates a
physical column and defines dependency-driven invalidation, and MUST follow explicit
migration rules. Until then, materialization is unsupported.

#### Scenario: Materialization requires explicit design

- **WHEN** a caller requests or the model implies making a computed field stored
- **THEN** the Data Engine requires an explicit materialized field declaration and migration, otherwise returns `UnsupportedCapability`
