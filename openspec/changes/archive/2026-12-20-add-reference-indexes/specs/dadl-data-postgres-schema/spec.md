## ADDED Requirements

### Requirement: Reference column indexes

PostgreSQL DDL mapping SHALL create deterministic idempotent indexes on physical
non-computed reference-field columns when tables/fields are created or altered.
Index names MUST be bounded/deterministic and reference indexes MUST not duplicate
unique constraint indexes; existing schema apply/destructive/backfill semantics MUST
remain unchanged.

#### Scenario: Initial and added reference fields are indexed

- **WHEN** a schema plan creates a table with a reference field or adds a reference field to an existing table
- **THEN** PostgreSQL `pg_indexes` contains an index on that reference column for the application schema

#### Scenario: Non-reference and computed fields are not indexed

- **WHEN** tables contain scalar/computed fields without references
- **THEN** no automatic reference indexes are created for those fields and existing DDL/migration tests still pass
