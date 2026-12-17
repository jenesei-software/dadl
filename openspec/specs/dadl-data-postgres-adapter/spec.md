# dadl-data-postgres-adapter Specification

## Purpose

Define the PostgreSQL `StoragePort` implementation behavior for connection/capabilities,
transactions, CRUD constraints, optimistic concurrency, typed queries, and error mapping.

## Requirements

### Requirement: PostgreSQL connection and capabilities

`PostgresStorage` SHALL connect with `tokio-postgres` (`NoTls`), bind to an `app_id`,
bootstrap `_dadl`, and implement `StoragePort`. Its capabilities MUST advertise
transactions with isolation levels `ReadCommitted`/`RepeatableRead`/`Serializable`,
transactional DDL, JSON extension, all baseline filter operators, sorting, pagination,
optimistic concurrency, and additive/backfill/destructive schema classes.

#### Scenario: Connect and capability report

- **WHEN** the adapter connects to PostgreSQL with a valid URL and app id
- **THEN** `capabilities()` reports the PostgreSQL support descriptor including additive, backfill, and destructive classes and the adapter is usable through `StoragePort`

### Requirement: PostgreSQL transactions and optimistic concurrency

Mutations SHALL run inside an explicit PostgreSQL transaction (`BEGIN`/`COMMIT`/
`ROLLBACK`). Mutations outside a transaction MUST fail with `AdapterFailure`; rollback
MUST discard writes. Updates/deletes MUST enforce expected `_version`: mismatch returns
`ConcurrencyConflict` with the stored row unchanged; matching update MUST increment
`_version`. Platform UUID `_id`, `_version`, and opaque JSON `_extra` MUST round-trip.

#### Scenario: Rollback and mutation outside transaction

- **WHEN** a transaction writes and rolls back, or a mutation runs without a transaction
- **THEN** rolled-back writes are absent and the outside-transaction call returns `AdapterFailure`

#### Scenario: Stale version conflicts and version increments

- **WHEN** an update/delete uses a stale expected version, or a matching update succeeds
- **THEN** stale calls fail with `ConcurrencyConflict` without overwriting, and matching update increments `_version` while preserving/updating `_extra`

### Requirement: PostgreSQL CRUD validation and constraint mapping

CRUD SHALL validate records against the active model (defaults, required, type, enum)
and map PostgreSQL constraint failures to `ConstraintViolation` kinds: unique -> `Unique`,
foreign-key/delete-referenced -> `ForeignKey`, not-null -> `NotNull`, check -> `Check`.
Unknown entity MUST return `NotFound`; unknown field MUST return `SchemaConflict`.

#### Scenario: Defaults required type enum validation

- **WHEN** records are inserted with omitted defaults, missing required values, wrong types, or undeclared enum values
- **THEN** defaults are stored and invalid values return the corresponding `ConstraintViolation` kinds

#### Scenario: Unique foreign key and delete restrict mapping

- **WHEN** PostgreSQL rejects duplicate unique values, missing FK targets, or deletion of referenced rows
- **THEN** the adapter returns `ConstraintViolation` with `Unique` or `ForeignKey` kind mapped from provider errors

#### Scenario: Unknown entity and field errors

- **WHEN** CRUD names an undeclared entity or field
- **THEN** the adapter returns `NotFound` for unknown entity and `SchemaConflict` for unknown field

### Requirement: PostgreSQL typed queries

`query` SHALL validate fields, operators, and page limits, translate filters/sorts/page
to parameterized SQL over stored columns, append `_id` tie-breaker, and return `Page`
with deterministic items, total, limit, and offset. Invalid queries MUST return
`InvalidQuery` before SQL execution.

#### Scenario: Deterministic filtered sorted page

- **WHEN** a valid typed query filters, sorts, and paginates stored records
- **THEN** results match the filter in deterministic sort then `_id` order with correct total and pagination metadata

#### Scenario: Invalid query rejected

- **WHEN** a query names an unknown field/entity, invalid literal, invalid operator, or invalid pagination
- **THEN** the adapter returns `InvalidQuery` without executing SQL
