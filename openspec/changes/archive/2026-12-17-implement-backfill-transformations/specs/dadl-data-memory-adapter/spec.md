## Purpose

Update the in-memory adapter capability and schema-application behavior to execute
declared backfill transformations atomically instead of rejecting Backfill plans.

## MODIFIED Requirements

### Requirement: Schema state and safe plan application

`schema_state` SHALL return active model and migration history. `apply_schema_plan`
SHALL require matching `from_version`, apply additive changes, execute backfill
transformations, and reject destructive changes with `MigrationRequired` unless
`allow_destructive` is true. Success records applied migration with plan hash and
activates target; failure records failed migration and keeps previous active state.
Applying while a transaction is open MUST fail with `SchemaConflict`.

#### Scenario: Initial and additive schema plan activates version

- **WHEN** an initial or additive plan with matching `from_version` and only additive changes is applied
- **THEN** tables exist for target entities, added fields receive defaults or null, an applied migration record is stored, and the target model version is active

#### Scenario: Destructive plan blocked without opt-in

- **WHEN** a plan contains a destructive change and `allow_destructive` is false
- **THEN** apply fails with `MigrationRequired`, a failed migration is recorded, and the previous active model and tables stay unchanged

#### Scenario: Destructive plan applies with explicit opt-in

- **WHEN** a destructive plan is applied with `allow_destructive: true`
- **THEN** dropped entities/fields are removed, an applied migration is recorded, and the target version becomes active

#### Scenario: Backfill plan unsupported

- **WHEN** a plan contains backfill changes with valid data and transformations
- **THEN** the adapter executes them atomically instead of rejecting them, records applied migration, and activates the target version

### Requirement: Capability enforcement

`InMemoryStorage` SHALL report only capabilities it implements, including additive,
backfill, and destructive schema classes, and MUST reject unsupported operations such
as nested transactions with `UnsupportedCapability` without partial changes.

#### Scenario: Nested transaction is rejected

- **WHEN** `begin_transaction` is called while a transaction is already active
- **THEN** the adapter returns `UnsupportedCapability` and keeps the active transaction usable
