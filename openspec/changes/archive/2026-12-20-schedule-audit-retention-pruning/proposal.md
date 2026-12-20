## Why

R-03 remaining gap: audit retention pruning only ran once at runtime startup, so a
long-running process never cleaned up newly-aging audit rows without external
scheduling.

## What Changes

- Add `audit_retention_interval_seconds` runtime option and CLI/env
  `--audit-retention-interval-seconds` / `DADL_AUDIT_RETENTION_INTERVAL_SECONDS`
  (default 3600, `0` disables periodic runs).
- When audit retention is configured and interval > 0, runtime spawns a background
  tokio task (weak reference to runtime state) that periodically prunes audit rows in
  a transaction using the same lease/transaction path as startup; errors are ignored
  and the loop continues; task stops when runtime is dropped.
- Add runtime test proving an audit entry created after startup is removed by the
  periodic task; update docs/roadmap.

## Capabilities

- `dadl-workflow-audit` (modified): periodic in-process audit retention pruning.

## Assumptions

- CLI default interval is 3600s; library `SecurityOptions` default 0 keeps periodic
  scheduling opt-in and preserves existing startup-only behavior unless set.
- Startup pruning remains immediate; periodic loop skips the immediate tick and runs
  every configured interval. Errors do not crash the server and are retried next tick.
