# dadl-data-port Specification

## Purpose

Define the provider-neutral logical storage port contract, adapter capabilities,
transaction and concurrency semantics, query behavior, and stable error taxonomy for
the DADL Data Engine.

## Requirements

### Requirement: Provider-neutral port contract

The Data Engine storage port SHALL define provider-neutral operations and data types
for applying a schema plan, opening/completing a transaction, inserting, reading,
updating and deleting records, querying with filter/sort/pagination, and reading
adapter capabilities. Logical DTOs and traits MUST NOT expose SQL strings, driver
row types, connection handles, or PostgreSQL-specific values.

#### Scenario: Provider-neutral swap

- **WHEN** two adapters implement the storage port for different storage providers
- **THEN** the Application Model, schema-plan, query, record, capability, and error DTOs remain identical and only the adapter implementation changes

### Requirement: Explicit adapter capabilities

Every adapter SHALL expose a structured capability descriptor covering transactions
and isolation support, transactional DDL, JSONB support, supported filter/sort
operators, pagination, and optimistic concurrency. The port MUST reject an operation
that requires a capability the adapter does not declare with an
`UnsupportedCapability` error and MUST NOT silently emulate the missing capability.

#### Scenario: Unsupported capability is rejected

- **WHEN** a caller invokes an operation that needs a capability absent from the adapter descriptor
- **THEN** the port returns `UnsupportedCapability` without executing a partial provider operation

### Requirement: Transaction and optimistic concurrency semantics

The port SHALL group record mutations into a unit of work that either commits or
rolls back, and any failed operation inside a unit MUST prevent partial writes from
being committed. Records carry a platform version; an update supplied with a stale
expected version MUST fail with `ConcurrencyConflict` and MUST NOT overwrite the newer
record.

#### Scenario: Failed unit rolls back

- **WHEN** a transaction performs a valid write and then a failing operation
- **THEN** the transaction rolls back and the earlier write is not visible

#### Scenario: Stale version conflicts

- **WHEN** an update supplies an expected record version older than the stored version
- **THEN** the update fails with `ConcurrencyConflict` and the stored record remains unchanged

### Requirement: Query semantics and validation

The port SHALL express typed queries with filters, sorting, and deterministic
pagination over stored fields. Queries referencing an unknown field, unsupported
operator, or invalid pagination MUST be rejected with `InvalidQuery` before execution.
Query results MUST be deterministically ordered when a sort or pagination is requested.

#### Scenario: Valid query paginates deterministically

- **WHEN** a typed query with filters, sorting, and a page request is executed against a conforming adapter
- **THEN** the returned page order is deterministic and matches the requested filter, sort, and pagination

#### Scenario: Invalid query is rejected

- **WHEN** a query filters or sorts by an unknown field or uses an invalid operator
- **THEN** the port returns `InvalidQuery` without executing the query

### Requirement: Stable error taxonomy

The port SHALL map adapter failures to stable logical categories:
`NotFound`, `ConstraintViolation`, `ConcurrencyConflict`, `InvalidQuery`,
`UnsupportedCapability`, `SchemaConflict`, `MigrationRequired`, and
`AdapterFailure`. Provider error codes or raw driver messages MUST NOT be required for
callers to distinguish these categories.

#### Scenario: Provider violation maps to logical error

- **WHEN** an adapter encounters a provider-specific unique or foreign-key violation
- **THEN** the port returns `ConstraintViolation` with a stable violation kind and without requiring the caller to parse provider error codes
