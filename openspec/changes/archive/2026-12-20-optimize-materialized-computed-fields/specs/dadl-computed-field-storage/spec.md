## ADDED Requirements

### Requirement: Incremental materialized invalidation and pushdown

Adapters SHALL recompute materialized computed fields only for the mutated record and
records reachable through reverse reference edges from it (covering nested reference
chains), instead of rewriting unrelated rows; migrations still backfill all rows.
PostgreSQL query filter/sort/expression pushdown SHALL read the stored physical column
for materialized computed fields rather than re-expanding their expressions.

#### Scenario: Unrelated records are not rewritten

- **WHEN** a record is updated or a referenced target changes while another record is not connected through references
- **THEN** related records get fresh materialized values and unrelated rows retain their existing stored values untouched

#### Scenario: Materialized field query pushdown

- **WHEN** a PostgreSQL query filters or sorts by a materialized computed field
- **THEN** the query uses the stored column and returns correct matching/ordered rows after writes
