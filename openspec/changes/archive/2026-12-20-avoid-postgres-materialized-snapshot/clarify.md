# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Loader** -> decision: PostgreSQL `load_materialized_inputs_for`: build reverse reference edges from model; BFS affected set via `SELECT _id::text FROM schema.child WHERE field = $1::text::uuid`; then batch fetch affected + forward reference targets (`SELECT select_columns ... WHERE _id = ANY($1::text[]::uuid[])`) recursively; feed tables to existing `evaluate_materialized_fields_for_records`; keep `load_all_tables` for migration `refresh_materialized_fields`.
- **Tests/docs** -> decision: existing Postgres materialized chain test passed; add nested chain test with intermediate `user` (no materialized) and stale unrelated row check; update docs/data-engine remove snapshot limitation and roadmap D-02 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Very wide batch sizes for huge fan-out | Memory/query size | Batch fetch per entity; later batching optimization if needed | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
