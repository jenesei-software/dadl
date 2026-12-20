## Why

D-02 follow-up: PostgreSQL targeted materialized-field recomputation still loaded
every row of every model entity (`load_all_tables`) before evaluating only affected
records, making writes scale with total database size.

## What Changes

- Add PostgreSQL targeted input loader for materialized refresh: discover affected
  records through reverse reference queries, fetch only affected + transitively
  referenced forward target rows by id batches, then feed that minimal table map to
  existing invalidation/evaluation logic.
- Keep full backfill loader for migration refresh; targeted insert/update/delete path
  no longer performs full-table snapshot queries.
- Add PostgreSQL conformance test for nested reference chains (intermediate entity
  without materialized fields) and stale-unrelated-row preservation; docs/roadmap.

## Capabilities

- `dadl-computed-field-storage` (modified): PostgreSQL targeted evaluation input
  loading.

## Assumptions

- Expressions only traverse stored/current and forward reference paths; reverse
  affected-set discovery is performed in SQL using reference fields/indexes.
