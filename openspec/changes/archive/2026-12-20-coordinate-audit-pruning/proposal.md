## Why

R-03 follow-up: periodic workflow-audit pruning runs independently in every runtime
replica sharing a database, duplicating delete sweeps and contending on audit rows.
PostgreSQL can coordinate pruning with a transaction-scoped advisory lock.

## What Changes

- Add optional `StoragePort::try_acquire_maintenance_lock(lock_name) -> Result<bool>`
  defaulting to `Ok(true)`; PostgreSQL returns the boolean from
  `pg_try_advisory_xact_lock(hashtext(app_id), hashtext(lock_name))` inside the active
  transaction.
- Refactor runtime startup/periodic audit pruning to begin a transaction, acquire the
  `workflow-audit-prune` maintenance lock, prune only when acquired, and rollback/skip
  otherwise; errors still roll back.
- Add PostgreSQL conformance test for cross-session lock exclusivity/release; docs and
  roadmap update R-03 multi-replica coordination complete.

## Capabilities

- `dadl-data-port-api` (modified): optional maintenance lock operation.
- `dadl-data-postgres-adapter` (modified): advisory transaction lock.
- `dadl-workflow-audit` (modified): coordinated pruning.

## Assumptions

- Lock is transaction-scoped and released by commit/rollback; in-memory/custom adapters
  default to always acquiring so single-process pruning behavior is unchanged.
