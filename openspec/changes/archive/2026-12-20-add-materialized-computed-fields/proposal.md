## Why

D-02 follow-up: the design in `docs/data-engine.md` §8.4 specifies explicit
materialization for computed fields (`materialized: true`), physical columns for
adapters that support it, write-time recomputation with dependency/reference
invalidation, migration/backfill, and capability enforcement. Virtual computed
fields remain the default.

## What Changes

- Add `materialized` boolean to `FieldModel` (serialized only when true), parse and
  validate it in the analyzer only on computed fields.
- Add `materialized_computed_fields` capability flag; reject materialized models on
  adapters without it with `UnsupportedCapability`.
- Treat materialized computed fields as physical columns in schema planner, memory
  and PostgreSQL adapters (DDL, metadata, inserts/updates/deletes, migrations/backfill),
  recomputing all materialized fields in dependency order inside the write/migration
  transaction so cross-record reference changes cannot leave stale values.
- Keep materialized stored columns out of client-writable `fields` and runtime API
  `fields` output; expose values via `computed` and query pushdown.
- Add model/analyzer/planner/storage/migration/capability tests and docs updates.

## Capabilities

- `dadl-computed-field-storage` (modified): materialized computed-field storage
  contract and capability enforcement.

## Assumptions

- Materialization is explicit and opt-in; default virtual behavior and canonical JSON
  for virtual fields are unchanged.
- Adapters recompute all materialized fields for affected model entities after each
  mutation/migration within the existing transaction; deterministic and complete for
  same-record and cross-record reference invalidation, with rollback on failure.
- Read responses continue to derive `computed` values from expressions (stored values
  are the physical cache and must agree); client writes to computed fields remain
  rejected.
