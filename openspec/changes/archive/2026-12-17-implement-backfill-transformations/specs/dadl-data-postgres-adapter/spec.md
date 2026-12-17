## Purpose

Update the PostgreSQL adapter capability descriptor to advertise Backfill schema
transformations now that they are executable.

## MODIFIED Requirements

### Requirement: PostgreSQL connection and capabilities

`PostgresStorage` SHALL connect with `tokio-postgres` (`NoTls`), bind to an `app_id`,
bootstrap `_dadl`, and implement `StoragePort`. Its capabilities MUST advertise
transactions with isolation levels `ReadCommitted`/`RepeatableRead`/`Serializable`,
transactional DDL, JSON extension, all baseline filter operators, sorting, pagination,
optimistic concurrency, and additive/backfill/destructive schema classes.

#### Scenario: Connect and capability report

- **WHEN** the adapter connects to PostgreSQL with a valid URL and app id
- **THEN** `capabilities()` reports the PostgreSQL support descriptor including additive, backfill, and destructive classes and the adapter is usable through `StoragePort`
