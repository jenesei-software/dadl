## ADDED Requirements

### Requirement: Materialized computed-field declaration

A computed field MAY declare `materialized: true`; non-computed fields MUST reject
`materialized`. Materialized computed fields remain non-writable by clients and keep
the same dependency/type validation as virtual computed fields. Canonical JSON MUST
omit `materialized` when false so virtual models are unchanged.

#### Scenario: Declaration validation and canonical compatibility

- **WHEN** a model declares `materialized: true` on a computed field, or `materialized` on a stored field, or non-boolean materialized
- **THEN** the computed field is accepted as materialized, the stored-field case returns a validation error at the field path, and virtual models keep identical canonical JSON

#### Scenario: Client writes remain rejected

- **WHEN** a client attempts to create or update a record with a materialized computed field in `fields`
- **THEN** the write fails as a computed-field write error and API record JSON exposes the value only under `computed`

### Requirement: Physical materialized columns and recomputation

Adapters advertising `materialized_computed_fields` SHALL map materialized computed
fields to physical columns. Writes and migrations MUST recompute and persist values
inside the transaction, refresh dependent records when stored or referenced records
change, and roll back on recomputation failure.

#### Scenario: Physical storage and same/cross-record invalidation

- **WHEN** a record with materialized fields is inserted, updated, or a referenced target changes
- **THEN** the adapter stores recomputed values in the physical column and dependent records have fresh values after commit, using the same transaction

#### Scenario: Migration enable/disable and rollback

- **WHEN** materialization is enabled on an existing virtual computed field, disabled, or recomputation fails
- **THEN** enabling backfills existing rows, disabling requires destructive opt-in, and failure rolls back leaving prior values/model unchanged

### Requirement: Materialized capability enforcement

Adapters without the `materialized_computed_fields` capability MUST reject schema
plans containing materialized computed fields with `UnsupportedCapability`. Plans MUST
add materialized columns with backfill, drop them as destructive, and support type
changes.

#### Scenario: Unsupported adapter rejected

- **WHEN** a schema plan contains materialized computed fields and the adapter capability is false
- **THEN** applying the plan fails with `UnsupportedCapability`
