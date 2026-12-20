## ADDED Requirements

### Requirement: Targeted PostgreSQL materialized evaluation inputs

PostgreSQL targeted materialized-field refresh MUST NOT load full entity table
snapshots; it SHALL discover affected records by reference-field queries and load only
affected records plus transitively referenced target records needed for expression
evaluation, preserving nested reference-chain invalidation and unrelated-row safety.
Migrations MAY continue full-table backfill recomputation.

#### Scenario: Nested chain targeted refresh without full snapshots

- **WHEN** a referenced record changes through a nested reference chain (including intermediate entities without materialized fields) on PostgreSQL
- **THEN** downstream materialized fields refresh correctly using minimal targeted queries, unrelated rows remain untouched, and no full-table snapshot is used for targeted refresh
