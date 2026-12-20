# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Config** -> decision: SecurityOptions `audit_retention_interval_seconds: u64`; CLI `--audit-retention-interval-seconds` env `DADL_AUDIT_RETENTION_INTERVAL_SECONDS` default 3600; 0 disables periodic.
- **Task** -> decision: add tokio "time" feature; after Runtime constructed, if days Some and interval>0, tokio Handle::try_current spawns loop using Weak<RuntimeInner>; ticker with Skip missed tick; consume immediate tick then each tick upgrade weak, else break; prune via storage lease + begin/commit/rollback; ignore errors and continue.
- **Startup** -> decision: keep immediate startup prune transaction before serving; periodic handles subsequent aging rows.
- **Tests/docs** -> decision: runtime_api test with workflow transition creates audit after startup (days=0, interval 1), poll history until total 0 within timeout; docs runtime flag/section and roadmap R-03 periodic scheduling done.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Multi-instance scheduling duplication | Concurrent prunes | Idempotent deletes/transactions; coordinator/leader election out of scope | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
