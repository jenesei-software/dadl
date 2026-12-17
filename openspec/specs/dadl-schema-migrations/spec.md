# dadl-schema-migrations Specification

## Purpose

Define schema-plan generation, change classification, safe application and activation
rules, rename and type-change handling, and migration history for versioned DADL
Application Models.

## Requirements

### Requirement: Schema plan generation and classification

The schema planner SHALL compare the active Application Model version and recorded
schema state with the target model version and produce an ordered, inspectable plan
without modifying storage. Every change MUST be classified as `additive`, `backfill`,
or `destructive`. Adding a table or nullable column or attribute MUST be additive;
changes requiring data rewrite or transformation MUST be backfill; dropping or
incompatibly changing existing physical objects MUST be destructive.

#### Scenario: Additive change plan

- **WHEN** the target model adds a new entity or a new optional field
- **THEN** the plan contains only additive changes and applying it does not rewrite existing rows

#### Scenario: Destructive change plan

- **WHEN** the target model removes a stored field or incompatibly narrows its type
- **THEN** the plan marks the corresponding change as destructive

### Requirement: Safe apply, opt-in, and history

Additive changes MAY apply automatically in order. Backfill MUST run as an explicit
transformation step. Destructive changes MUST NOT apply automatically and require
explicit opt-in; otherwise the port returns `MigrationRequired` or blocked status with
storage unchanged. Successful apply MUST record from/to version, plan hash, and status
in `_dadl.schema_migrations`, then activate the target version. Failed apply MUST NOT
activate the target version and keeps the previous one active.

#### Scenario: Destructive migration is blocked without opt-in

- **WHEN** a plan contains a destructive change and the caller does not provide explicit opt-in
- **THEN** applying the plan fails with `MigrationRequired` or blocked status and neither schema nor active model version changes

#### Scenario: Successful migration records history and activates version

- **WHEN** an allowed plan is applied successfully
- **THEN** a successful migration row with from/to version and plan hash is recorded and the target model version becomes active

#### Scenario: Failed migration keeps previous version active

- **WHEN** applying a plan fails during schema execution
- **THEN** the previous active model version remains current and the failure is recorded without advancing to the target version

### Requirement: Rename and type-change policy

A physical rename preserving a stable logical identifier MUST preserve existing rows
and be classified as a rename. A rename without stable identity MUST be treated as
destructive drop/add. A type change MUST be classified as backfill when a safe explicit
conversion exists and as destructive when conversion is incompatible or lossy.

#### Scenario: Rename and type change classification

- **WHEN** a target model renames a schema object or changes a field's type
- **THEN** stable-identifier renames preserve data, unstable renames are destructive, safe conversions are backfill, and incompatible conversions are destructive
