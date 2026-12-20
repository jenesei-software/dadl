# dadl-computed-field-storage Specification

## Purpose

Define the v1 virtual storage policy for computed fields across the schema planner and
memory/PostgreSQL Data Engine adapters.

## Requirements

### Requirement: Computed fields have no physical storage

Schema planner and adapters SHALL ignore computed fields when generating DDL, schema
objects, and storage diffs: `CreateEntity`/`AddField` MUST NOT create columns/foreign
keys for computed fields, computed field renames/changes MUST NOT produce physical
changes, and `_dadl.schema_objects` MUST NOT record computed fields. A stored<->computed
transition for the same field id MUST be treated as dropping/adding the physical
column (destructive/additive as appropriate).

#### Scenario: Initial schema excludes computed fields

- **WHEN** an entity declares stored and computed fields and its schema plan is applied to memory or PostgreSQL adapters
- **THEN** physical tables/columns/schema_objects contain only stored fields and platform columns

#### Scenario: Stored-to-computed transition drops physical column

- **WHEN** a field with a stable id changes from stored to computed in a target model
- **THEN** the planner emits a destructive physical field drop and target schema/records no longer store that field

### Requirement: CRUD ignores computed fields

Record insert/update validation, defaults, unique/foreign-key checks, and stored field
maps MUST ignore computed fields. Records returned by adapters contain stored fields
only; expressions are not evaluated by the Data Engine in this slice.

#### Scenario: Insert succeeds without supplying computed values

- **WHEN** a record is inserted with only stored fields while the entity declares computed fields
- **THEN** the record is stored/returned without computed field entries and queryable stored fields remain intact

### Requirement: Computed fields are not queryable in v1

Query validation in memory and PostgreSQL adapters MUST reject filters and sorting
referencing computed fields with `InvalidQuery`, including computed fields with valid
stored types.

#### Scenario: Computed filter and sort are rejected

- **WHEN** a query filters or sorts by a computed field
- **THEN** the adapter returns `InvalidQuery` without executing the query

### Requirement: Materialized computed-field declaration

A computed field MAY declare `materialized: true`; non-computed fields MUST reject
`materialized`. Materialized computed fields remain non-writable by clients and keep
the same dependency/type validation as virtual computed fields. Canonical JSON MUST
omit `materialized` when false so virtual models are unchanged.

#### Scenario: Declaration validation and canonical compatibility

- **WHEN** a model declares `materialized: true` on a computed field, or `materialized` on a stored field, or non-boolean materialized
- **THEN** the computed field is accepted as materialized, the stored-field case returns a validation error at the field path, and virtual models keep identical canonical JSON

#### Scenario: Client writes remain rejected

- **WHEN** a client attempts to create or update a record with a materialized computed field in `fields`
- **THEN** the write fails as a computed-field write error and API record JSON exposes the value only under `computed`

### Requirement: Physical materialized columns and recomputation

Adapters advertising `materialized_computed_fields` SHALL map materialized computed
fields to physical columns. Writes and migrations MUST recompute and persist values
inside the transaction, refresh dependent records when stored or referenced records
change, and roll back on recomputation failure.

#### Scenario: Physical storage and same/cross-record invalidation

- **WHEN** a record with materialized fields is inserted, updated, or a referenced target changes
- **THEN** the adapter stores recomputed values in the physical column and dependent records have fresh values after commit, using the same transaction

#### Scenario: Migration enable/disable and rollback

- **WHEN** materialization is enabled on an existing virtual computed field, disabled, or recomputation fails
- **THEN** enabling backfills existing rows, disabling requires destructive opt-in, and failure rolls back leaving prior values/model unchanged

### Requirement: Materialized capability enforcement

Adapters without the `materialized_computed_fields` capability MUST reject schema
plans containing materialized computed fields with `UnsupportedCapability`. Plans MUST
add materialized columns with backfill, drop them as destructive, and support type
changes.

#### Scenario: Unsupported adapter rejected

- **WHEN** a schema plan contains materialized computed fields and the adapter capability is false
- **THEN** applying the plan fails with `UnsupportedCapability`

### Requirement: Incremental materialized invalidation and pushdown

Adapters SHALL recompute materialized computed fields only for the mutated record and
records reachable through reverse reference edges from it (covering nested reference
chains), instead of rewriting unrelated rows; migrations still backfill all rows.
PostgreSQL query filter/sort/expression pushdown SHALL read the stored physical column
for materialized computed fields rather than re-expanding their expressions.

#### Scenario: Unrelated records are not rewritten

- **WHEN** a record is updated or a referenced target changes while another record is not connected through references
- **THEN** related records get fresh materialized values and unrelated rows retain their existing stored values untouched

#### Scenario: Materialized field query pushdown

- **WHEN** a PostgreSQL query filters or sorts by a materialized computed field
- **THEN** the query uses the stored column and returns correct matching/ordered rows after writes

### Requirement: Targeted PostgreSQL materialized evaluation inputs

PostgreSQL targeted materialized-field refresh MUST NOT load full entity table
snapshots; it SHALL discover affected records by reference-field queries and load only
affected records plus transitively referenced target records needed for expression
evaluation, preserving nested reference-chain invalidation and unrelated-row safety.
Migrations MAY continue full-table backfill recomputation.

#### Scenario: Nested chain targeted refresh without full snapshots

- **WHEN** a referenced record changes through a nested reference chain (including intermediate entities without materialized fields) on PostgreSQL
- **THEN** downstream materialized fields refresh correctly using minimal targeted queries, unrelated rows remain untouched, and no full-table snapshot is used for targeted refresh
