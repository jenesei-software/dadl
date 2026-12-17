# dadl-data-memory-adapter Specification

## Purpose

Define the behavior of the in-memory conformance adapter implementing the DADL
storage port for tests: transactions, CRUD constraints, concurrency, queries, schema
plan application, and capability enforcement.

## Requirements

### Requirement: Transactional unit of work

The adapter SHALL provide `begin_transaction`, `commit_transaction`, and
`rollback_transaction`. Mutations run inside an active transaction and become visible
only on commit; rollback discards them, and a failed operation MUST prevent partial
writes from committing. Mutations outside an active transaction MUST fail with
`AdapterFailure`.

#### Scenario: Failed operation rolls back transaction

- **WHEN** a transaction contains a valid insert followed by a failing insert and then rolls back
- **THEN** neither insert is visible after rollback and the committed state is unchanged

#### Scenario: Mutations require an active transaction

- **WHEN** insert, update, or delete is called without `begin_transaction`
- **THEN** the adapter returns `AdapterFailure` and does not modify committed state

### Requirement: Optimistic concurrency and record CRUD

The adapter SHALL assign new records `version = 1`, store logical fields and opaque
JSON `extra`, and support `get`, `update`, and `delete`. Updates and deletes require
an expected version: mismatch MUST fail with `ConcurrencyConflict` and leave the record
unchanged; matching update MUST increment the version. Missing records MUST return
`NotFound`.

#### Scenario: Stale version conflicts without overwriting

- **WHEN** an update or delete supplies an expected version different from the stored record
- **THEN** the operation fails with `ConcurrencyConflict` and the stored record remains unchanged

#### Scenario: Update increments version and extra round-trips

- **WHEN** an insert and a matching-version update succeed and are committed
- **THEN** the record version increments, updated fields are returned, and opaque JSON `extra` is preserved without typed query semantics

### Requirement: Data validation against the active model

The adapter SHALL validate inserted/updated records against the active Application
Model: missing/null required fields produce `ConstraintViolation(NotNull)`; wrong
type or enum value produces `ConstraintViolation(Check)`; duplicate unique values
produce `ConstraintViolation(Unique)`; missing reference targets or deleting
referenced rows produce `ConstraintViolation(ForeignKey)`. Optional defaults apply,
otherwise null. Unknown entities return `NotFound`; unknown fields return
`SchemaConflict`.

#### Scenario: Defaults and required, type, and enum checks

- **WHEN** a record omits an optional field with a default, omits a required field, uses a wrong type, or uses an undeclared enum value
- **THEN** the default is applied and each invalid input returns the corresponding constraint violation kind

#### Scenario: Unique, foreign key, and delete restrict

- **WHEN** a record duplicates a unique field, references a missing target id, or deletes a record still referenced by another record
- **THEN** the adapter returns `ConstraintViolation` with `Unique` or `ForeignKey` kind and leaves data unchanged

#### Scenario: Unknown entity and field errors

- **WHEN** a record operation names an undeclared entity or an undeclared field
- **THEN** the adapter returns `NotFound` for the unknown entity and `SchemaConflict` for the unknown field

### Requirement: Query validation, filtering, sorting, and pagination

The adapter SHALL validate queries before execution: unknown entity/field, unsupported
operator, or invalid pagination MUST return `InvalidQuery`. Valid queries MUST apply
typed equality/ordering/in/null filters and logical combinators, deterministic sorting
with `_id` tie-breaker, and limit/offset pagination returning a `Page` with items,
total, limit, and offset.

#### Scenario: Valid query returns deterministic page

- **WHEN** a valid query filters, sorts, and paginates records
- **THEN** items are returned in deterministic sort then `_id` order, `total` counts all matches, and limit/offset are echoed

#### Scenario: Invalid query is rejected

- **WHEN** a query names an unknown field, an unsupported filter operator, or invalid pagination such as zero/oversized limit
- **THEN** the adapter returns `InvalidQuery` without executing the query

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
