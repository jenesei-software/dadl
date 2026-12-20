# dadl-data-port-api Specification

## Purpose

Define the provider-neutral logical Rust API of the `dadl-data` crate: storage port
contract, capabilities, error taxonomy, record/query DTOs, and schema-plan types.

## Requirements

### Requirement: Provider-neutral crate and port trait

The `dadl-data` crate SHALL expose an async `StoragePort` trait covering capabilities,
schema state, schema-plan application, transaction begin/commit/rollback, insert, get,
update, delete, and query. Logical DTOs and traits MUST NOT expose SQL, driver rows,
connection handles, or PostgreSQL-specific types, and the crate MUST NOT depend on a
storage provider or SQL driver.

#### Scenario: Memory adapter implements the logical port

- **WHEN** a caller writes code generic over `StoragePort` and passes `InMemoryStorage`
- **THEN** all port operations compile and execute without provider-specific branches in the logical API

#### Scenario: No provider dependency in the port crate

- **WHEN** the `dadl-data` dependency graph is inspected
- **THEN** it contains no PostgreSQL/SQL driver dependency and its public API exposes only logical crate/model/JSON/UUID types

### Requirement: Adapter capability descriptor

`StorageCapabilities` SHALL describe transaction and isolation support, transactional
DDL, JSON extension support, supported filter operators, sorting, pagination,
optimistic concurrency, and supported schema-change classes. Capabilities MUST be
queryable through `StoragePort::capabilities`.

#### Scenario: Capabilities describe logical support

- **WHEN** an adapter's capabilities are read through the port
- **THEN** the descriptor exposes booleans/lists for transactions, isolation levels, DDL atomicity, JSON extension, filter operators, sort, pagination, optimistic concurrency, and schema change classes

### Requirement: Stable logical error taxonomy

`DataError` SHALL provide stable logical variants `NotFound`, `ConstraintViolation`,
`ConcurrencyConflict`, `InvalidQuery`, `UnsupportedCapability`, `SchemaConflict`,
`MigrationRequired`, and `AdapterFailure`. `ConstraintViolation` MUST carry a stable
violation kind covering unique, foreign-key, not-null, and check failures; callers
MUST NOT need provider error codes to distinguish errors.

#### Scenario: Error categories carry logical detail

- **WHEN** operations fail with record, constraint, query, schema, migration, or capability errors
- **THEN** the returned `DataError` variant identifies the logical category and constraint violations include a distinct stable kind

### Requirement: Record, value, query, and schema-plan DTOs

The crate SHALL define typed `DataValue` variants covering null, boolean, integer,
decimal, string, date, datetime, and UUID reference values; `Record`, `NewRecord`, and
`RecordPatch` with platform id/version/extra; typed `Query` with filters, sort, and
page request; and `SchemaState`, `SchemaPlan`, `SchemaChange`, `ChangeClass`,
`ApplyOptions`, `MigrationRecord`, and `MigrationStatus`. Records MUST carry logical
field maps, not provider rows.

#### Scenario: Logical DTOs model all MVP values and schema metadata

- **WHEN** a caller builds records, queries, and schema plans using crate DTOs
- **THEN** all MVP value kinds, filter/sort/page structures, change classes additive/backfill/destructive, and migration history records are representable without provider types

#### Scenario: Schema plan carries classification and deterministic hash

- **WHEN** a schema plan is constructed from changes and a target Application Model
- **THEN** it exposes ordered classified changes, from/to version, target model, and a deterministic plan hash used by migration records

### Requirement: Optional storage session factory

The `StoragePort` trait SHALL expose an object-safe optional session factory
`open_session(&self) -> Option<Box<dyn StoragePort>>` defaulting to `None`. Adapters
that share an underlying pool MUST return independent transaction-capable session
handles; adapters without session support keep the default and existing behavior.

#### Scenario: Generic StoragePort implementation remains compatible

- **WHEN** a caller writes code generic over `StoragePort` and passes `InMemoryStorage`
- **THEN** all existing operations compile and behave identically, and `open_session()` returns `None`

#### Scenario: Pooled adapter provides independent sessions

- **WHEN** a `PostgresStorage` calls `open_session()`
- **THEN** it receives a new storage handle sharing the pool/app/schema/model metadata with no active transaction and independent transaction lifecycle

### Requirement: Optional adapter pool statistics

`StoragePort` SHALL expose `pool_stats(&self) -> Option<PoolStats>` defaulting to
`None`; `PoolStats` carries `size`, `available`, `max_size`, and `waiting`.
PostgreSQL adapter MUST return pooled connection status; in-memory/custom adapters
remain compatible with the default.

#### Scenario: Pool stats exposed without breaking adapters

- **WHEN** capabilities/pool stats are queried on InMemoryStorage and PostgresStorage
- **THEN** memory returns None and PostgreSQL returns Some(deadpool status) while existing StoragePort implementations compile unchanged

### Requirement: Optional shared rate-limit bucket operation

`StoragePort` SHALL expose `take_rate_limit(bucket, capacity, refill_per_second) ->
Result<Option<bool>>` defaulting to `Ok(None)` (unsupported). Pooled/shared adapters
implementing it MUST atomically refill/consume a token bucket, return `Some(true)` when
a token was available, `Some(false)` when denied, and MUST NOT subtract tokens on
denied requests.

#### Scenario: Shared bucket refills and denies without penalty

- **WHEN** callers consume capacity tokens then request again before refill, then wait for refill
- **THEN** immediate extra requests return false without draining the bucket and a later request succeeds after refill

### Requirement: Optional maintenance lock operation

`StoragePort` SHALL expose `try_acquire_maintenance_lock(lock_name) -> Result<bool>`
defaulting to `Ok(true)` for adapters without shared coordination. Shared adapters
MUST return false when another live transaction holds the named lock and true when
acquired; locks MUST be scoped to the adapter transaction/app.

#### Scenario: Maintenance lock default and shared behavior

- **WHEN** a custom or in-memory adapter is asked for a maintenance lock or two PostgreSQL transactions request the same app/lock
- **THEN** default adapters return true and PostgreSQL grants the first transaction and denies the concurrent second until release
