## Why

D-03: PostgreSQL tables map reference fields to UUID foreign-key columns but do not
index them, so joins/policy/reference lookups on references cannot use indexes. Add
automatic deterministic indexes for physical reference columns.

## What Changes

- Add `create_reference_index_sql(schema, entity, field)` with deterministic bounded
  index name (`idx_<entity>_<field>`), `CREATE INDEX IF NOT EXISTS ... (column)`.
- Emit reference indexes from `create_table_sql` (initial entity creation) and
  `add_column_sql` (new reference fields), and ensure indexes after reference
  type/target/base-table alterations via idempotent DDL.
- Add PostgreSQL integration test verifying `pg_indexes` contains reference-column
  indexes for initial and added reference fields; update docs/data-engine and roadmap
  D-03.

## Capabilities

- `dadl-data-postgres-schema` (added): automatic PostgreSQL reference-column indexes.

## Assumptions

- Indexes are scoped to reference fields with a target (`reference` typed); unique
  columns already have unique indexes and are not duplicated.
- Index names follow existing deterministic `constraint_name` truncation/hash scheme
  so long entity/field names stay <=63 chars and deterministic.
- Field-masking SQL pushdown remains optional future refinement; reference indexes are
  implemented now.
