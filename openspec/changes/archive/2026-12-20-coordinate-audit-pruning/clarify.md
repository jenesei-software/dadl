# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Port** -> decision: `StoragePort::try_acquire_maintenance_lock(&mut self, lock_name: &str) -> Result<bool, DataError>` default `Ok(true)`; no new types/exports.
- **Postgres** -> decision: require active transaction; query `SELECT pg_try_advisory_xact_lock(hashtext($1), hashtext($2))` with `self.app_id` and lock_name; map errors; bool from row.
- **Runtime** -> decision: shared async helper `prune_audit_with_storage(storage, days)` begin transaction -> try lock "workflow-audit-prune" -> false: rollback return Ok(0); true: prune_workflow_audit then commit/rollback on error; used by startup (direct storage before wrapping) and periodic `prune_audit_once`.
- **Tests/docs** -> decision: Postgres conformance test cross-session exclusive/lock release; update docs/runtime audit retention, docs/roadmap R-03 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Long-running prune blocking other replicas | Replicas skip until next interval | Transaction-scoped lock; skip is acceptable | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
