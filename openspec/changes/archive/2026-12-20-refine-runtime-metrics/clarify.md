# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Port API** -> decision: define `PoolStats { size, available, max_size, waiting }` in `dadl-data` capabilities, export from lib; `StoragePort::pool_stats` default None; PostgresStorage returns `Some(self.pool.status().into())` mapping fields; memory/wrappers default None.
- **Metrics** -> decision: `Metrics` adds entity operation ok/error counters for operations [create,read,update,delete,list,query]; `record_entity_operation(operation, success)`; `render(&self, pool: Option<PoolStats>)` emits existing lines unchanged plus `# HELP/TYPE` and labeled operation lines both ok/error (zero included), pool gauges `available`, `in_use` (size - available), `max`, waiting.
- **Instrumentation** -> decision: create_entity/update_entity/delete_entity record around transaction helper result; read_entity around storage.get result; execute_query takes operation label "list"/"query" and records around storage.query result. Metrics handler async acquires storage lease and passes `pool_stats()`.
- **Tests/docs** -> decision: extend security_api metrics test to create/list/read/query note then assert labeled counters and pool zero gauges; docs/runtime.md metrics list update; roadmap R-05 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Per-entity labels on operation counters | Cardinality | Global operation labels only (bounded); per-entity optional future | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
