## Purpose

Update PostgreSQL safe schema-plan application to execute declared backfill
transformations transactionally with rollback and migration history semantics.

## MODIFIED Requirements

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
