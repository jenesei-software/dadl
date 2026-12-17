# dadl-backfill-transformations Specification

## Purpose

Define explicit backfill transformation metadata, planner attachment, and execution
semantics for safe type conversions, null/value filling, and constraint rebuilds.

## Requirements

### Requirement: Transformation metadata and planner API

`SchemaChange` SHALL carry `transformation: Option<BackfillTransformation>` included
in plan hash. `BackfillTransformation` SHALL support `Convert { from, to }`,
`FillNulls`, `FillWith(DataValue)`, `Validate`, `RebuildConstraint`.
`SchemaPlanner::plan_with_backfills` MUST attach: Convert for safe type; FillWith or
FillNulls for required AddField; FillNulls for required tightening; Validate for unique;
RebuildConstraint for values/target changes.

#### Scenario: Planner attaches explicit transformations

- **WHEN** a plan contains safe type conversion, required/null fill, unique, enum values, reference target, or required AddField changes
- **THEN** each Backfill change carries the corresponding transformation and explicit fill values come from `plan_with_backfills`

#### Scenario: Plan hash includes transformations

- **WHEN** the same changes are planned with different backfill transformations or fill values
- **THEN** their `plan_hash` values differ

### Requirement: Memory backfill execution

`InMemoryStorage` SHALL execute backfill transformations over cloned state: convert
safe values (text-family/enum unchanged with enum validation, `integer -> decimal`,
`date -> datetime` midnight UTC), fill missing/null values from `FillWith` or target
default, validate required/unique/enum/reference constraints, and commit only when all
records pass. Validation failures MUST return stable `ConstraintViolation` kinds and
leave committed state/model unchanged.

#### Scenario: Memory conversion and fill successes

- **WHEN** a backfill plan applies safe type conversion, required field fill with an explicit/default value, unique validation, enum values update, or reference target change to valid data
- **THEN** records are transformed/validated in place, migration is recorded applied, and target model version becomes active

#### Scenario: Memory backfill validation failure is atomic

- **WHEN** backfill conversion or validation fails (missing fill value, duplicate unique value, undeclared enum value, or missing reference target)
- **THEN** the adapter returns the corresponding `ConstraintViolation` kind and previous records/active model remain unchanged

### Requirement: PostgreSQL backfill execution

`PostgresStorage` SHALL execute backfill transformations atomically inside schema
apply: nullable AddField fill and SET NOT NULL, type conversion USING cast with
default/check rebuild, null fill and SET NOT NULL, unique add/drop, enum check rebuild,
reference FK replacement. Success records applied history/activation; failures MUST
roll back and record failed migration keeping previous active state.

#### Scenario: PostgreSQL backfill transformations apply

- **WHEN** planner-generated backfill plans for conversion/fill/unique/enum/reference changes are applied to valid data
- **THEN** PostgreSQL columns/data/constraints are updated, migration history is applied, and target version is active

#### Scenario: PostgreSQL backfill failure rolls back

- **WHEN** a backfill transformation violates data constraints (missing required fill, duplicate unique, invalid enum/reference)
- **THEN** PostgreSQL rolls back schema/data changes, records a failed migration, and keeps the previous active model version/schema
