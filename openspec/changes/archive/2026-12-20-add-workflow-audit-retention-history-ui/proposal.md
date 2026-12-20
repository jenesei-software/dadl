## Why

R-03 remaining follow-ups: operators need configurable retention/pruning for workflow
audit history and the web runtime needs a record history UI (including CSV export).

## What Changes

- Add `StoragePort::prune_workflow_audit(older_than_days)` default method; implement
  in memory and PostgreSQL adapters (transactional delete returning removed count).
- Add runtime security option `audit_retention_days` (CLI `--audit-retention-days`,
  env `DADL_AUDIT_RETENTION_DAYS`) that prunes old audit rows on startup in a
  transaction.
- Add card-page History panel in web runtime: loads paged history via API, renders
  transition rows (from/to/actor/occurred_at), and exports CSV through an
  authenticated download; add API/model types and tests.
- Update docs/roadmap and archive the change.

## Capabilities

- `dadl-workflow-audit` (modified): audit retention/pruning.
- `dadl-web-runtime` (modified): record history UI and CSV download.

## Assumptions

- `older_than_days=0` removes entries older than the current instant (useful for
  tests/administrative cleanup); negative not accepted by CLI type; startup pruning is
  sufficient for this slice and can be scheduled externally.
- History UI shows oldest-first rows from the existing endpoint (default page) and
  uses the existing `?format=csv` endpoint.
