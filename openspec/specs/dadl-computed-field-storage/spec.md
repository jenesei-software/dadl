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
