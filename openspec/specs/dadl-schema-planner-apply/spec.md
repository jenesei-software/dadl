# dadl-schema-planner-apply Specification

## Purpose

Define how the in-memory and PostgreSQL adapters execute planner-generated rename,
additive field alteration, and destructive field alteration changes.

## Requirements

### Requirement: Rename execution preserves data

`InMemoryStorage` and `PostgresStorage` SHALL execute `RenameEntity` and `RenameField`
changes preserving existing records. PostgreSQL MUST issue real `ALTER TABLE ... RENAME`
DDL; `_dadl.schema_objects` MUST keep the same logical id while updating its
`physical_name` to the new table/column name.

#### Scenario: Memory adapter rename preserves records

- **WHEN** an additive plan with entity and field renames preserving stable ids is applied to `InMemoryStorage`
- **THEN** existing records remain queryable under the new entity/field names with unchanged values and old names are gone

#### Scenario: PostgreSQL adapter rename preserves data and mapping

- **WHEN** a planner-generated rename plan is applied to `PostgresStorage` for a populated entity
- **THEN** PostgreSQL table/column names change, stored rows remain intact, and `_dadl.schema_objects` maps the same stable id to the new physical name

### Requirement: Additive AlterField execution

Adapters SHALL execute additive `AlterField` changes: default set/clear and `required`
true->false. Existing records MUST remain unchanged; future inserts MUST use the new
default; required relaxation MUST allow null values. PostgreSQL MUST execute matching
`ALTER TABLE ... ALTER COLUMN` DDL.

#### Scenario: Memory adapter additive AlterField

- **WHEN** an additive `AlterField` plan changes a default and relaxes required on an existing entity
- **THEN** existing records are unchanged, new inserts receive the new default, and null is accepted for the relaxed field

#### Scenario: PostgreSQL adapter additive AlterField

- **WHEN** the same additive `AlterField` plan is applied to `PostgresStorage`
- **THEN** PostgreSQL column default/nullability changes, existing rows stay intact, and subsequent insert behavior matches the new schema

### Requirement: Destructive AlterField type replacement

An `AlterField(Type)` change classified as `Destructive` MUST NOT apply without
`allow_destructive`; without opt-in adapters return `MigrationRequired` and keep prior
data/model. With `allow_destructive: true`, adapters MUST replace the field's column
definition (existing values reset to the new default or null) and activate the target
version. Plans containing `Backfill` changes MUST still fail with
`UnsupportedCapability`.

#### Scenario: Destructive type alteration requires opt-in

- **WHEN** a planner-generated destructive `AlterField(Type)` plan is applied without and then with `allow_destructive`
- **THEN** the first attempt returns `MigrationRequired` with previous model/data intact and the second applies the replacement and activates the target version

#### Scenario: Backfill plan remains unsupported

- **WHEN** a planner-generated plan contains a `Backfill` change
- **THEN** both adapters return `UnsupportedCapability` without applying the plan
