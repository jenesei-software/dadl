# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Storage port** -> decision: add default `prune_workflow_audit(&mut self, older_than_days: u32) -> Result<usize, DataError>` returning `UnsupportedCapability`; memory retains entries with occurred_at >= cutoff computed in UTC; PostgreSQL deletes `occurred_at < clock_timestamp() - ($2 || ' days')::interval` for app_id.
- **Runtime config** -> decision: `SecurityOptions.audit_retention_days: Option<u32>`; CLI arg `--audit-retention-days` with env `DADL_AUDIT_RETENTION_DAYS`; `Runtime::new` after schema setup runs begin/prune/commit (rollback on error) when set.
- **API/UI** -> decision: `DadlApi.history(entity,id)` GET JSON and `historyCsv(entity,id)` GET format=csv using shared auth headers; historyCsv returns text and checks errors; card page adds History toggle (loads rows when opened) and Export CSV button creating Blob download; shows history loading/error.
- **Tests/docs** -> decision: memory/PostgreSQL prune tests; web test click card Open then History and Export CSV using FakeApi history routes; docs/runtime.md retention + history UI/CSV, docs/web-runtime.md UI, roadmap R-03.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Automatic scheduled pruning loop | Long-running process cleanup | Startup prune plus external scheduling; future periodic job | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
