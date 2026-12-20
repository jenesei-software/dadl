## Why

D-02 follow-up: materialized computed fields currently recompute every row of every
entity on each mutation/query pushdown still expands expressions instead of using the
stored physical column. Complete the design's invalidation and pushdown optimization.

## What Changes

- Add record-level affected-set traversal using reverse reference edges from the
  active model; mutations recompute only the changed record plus records that
  transitively reference it (through any reference chain) inside the transaction.
- Keep migrations using full backfill recomputation (all rows).
- PostgreSQL query filter/sort and expression translation read the stored physical
  column for materialized computed fields instead of re-expanding their expressions.
- Add tests proving unaffected rows are not rewritten and materialized query pushdown
  works; update docs/roadmap.

## Capabilities

- `dadl-computed-field-storage` (modified): incremental dependency/reference
  invalidation and materialized column query pushdown.

## Assumptions

- Reference reverse-edge traversal covers direct and nested reference chains; deleting
  referenced records remains blocked by existing FK/restrict checks.
- Incremental evaluation still builds a table snapshot for expression resolution in
  this slice, but only updates affected rows; memory uses in-memory tables and full
  row-level targeting.
