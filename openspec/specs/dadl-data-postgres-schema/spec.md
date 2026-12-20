# dadl-data-postgres-schema Specification

## Purpose

Define PostgreSQL-specific `_dadl` metadata, application schema isolation, DDL mapping,
safe schema-plan application, migration history, and model version activation.

## Requirements

### Requirement: `_dadl` bootstrap and application isolation

`connect` SHALL idempotently create schema `_dadl` with tables `applications`,
`model_versions`, `schema_objects`, and `schema_migrations`, including a single-active
version index per app. It SHALL register/read the app's dedicated schema name in
`_dadl.applications`, create application tables only in that schema, and never store
application records in `_dadl`.

#### Scenario: Bootstrap and isolated app schema

- **WHEN** the adapter connects for an app id
- **THEN** `_dadl` tables exist idempotently, `_dadl.applications` records a unique schema name, and only platform metadata lives in `_dadl`

### Requirement: PostgreSQL DDL mapping

`CreateEntity` and `AddField` SHALL generate PostgreSQL DDL mapping platform columns
`_id uuid PRIMARY KEY`, `_version bigint NOT NULL DEFAULT 1`, `_extra jsonb NOT NULL
DEFAULT '{}'::jsonb`, scalar types (`text`, `bigint`, `numeric`, `boolean`, `date`,
`timestamptz`), required/unique/default constraints, enum `text + CHECK`, and
references as UUID columns with foreign keys to target `_id` and `ON DELETE RESTRICT`.

#### Scenario: Initial DDL creates mapped columns and constraints

- **WHEN** an initial schema plan creates entities with scalar fields, required/unique/default constraints, enum and reference fields
- **THEN** PostgreSQL tables contain mapped columns, platform columns, constraints, enum check, and FK with `ON DELETE RESTRICT`

### Requirement: Safe schema-plan application and metadata

`apply_schema_plan` SHALL require active `from_version` and target `to_version` match,
execute additive/backfill transformations atomically (DDL/data), reject Destructive
with `MigrationRequired` unless `allow_destructive`, and fail with `SchemaConflict`
during an open transaction. Success MUST record migration status/hash, model version
and schema-object metadata, and activate target; failure MUST roll back schema/data,
record failed migration, and keep previous active state.

#### Scenario: Initial and additive plans apply and activate

- **WHEN** initial and additive plans with matching versions are applied
- **THEN** tables and added fields exist, model version is active, schema objects map logical ids to physical names, and applied migrations contain plan hash

#### Scenario: Destructive plans require explicit opt-in

- **WHEN** a destructive plan is applied without and then with `allow_destructive`
- **THEN** first call returns `MigrationRequired`, records failed migration, keeps previous active state; second call drops objects, records applied migration, and activates target version

#### Scenario: Backfill and validation failures are rejected

- **WHEN** backfill execution fails validation or a plan has mismatched `from_version` or schema apply runs during an open transaction
- **THEN** backfill failure rolls back DDL/data with failed migration and previous active state; version mismatch returns `MigrationRequired`; open transaction returns `SchemaConflict`; target version is not activated

#### Scenario: Schema state returns active model and history

- **WHEN** `schema_state` is read after successful and failed attempts
- **THEN** it returns the active `ApplicationModel` and ordered migration records with status, versions, and plan hashes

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
