# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Affected traversal** -> decision: add `evaluate_materialized_fields_for_records(model, tables, seeds)` in dadl-data; build reverse reference map from non-computed reference fields (`target -> [(child_entity, field)]`), BFS seeds through matching UUID reference values; evaluate only affected records belonging to entities with materialized fields.
- **Memory mutations** -> decision: insert/update seed changed `(entity,id)`; delete no recompute (referenced deletes blocked); migrations full recompute.
- **PostgreSQL mutations** -> decision: insert/update call targeted refresh with seed; delete no refresh; migrations full refresh. Targeted refresh may load table snapshot for expression resolution but updates only affected rows map.
- **Pushdown** -> decision: `sql.rs` sort/field_sql and `sql_expr.rs` translate_path/translate_computed use physical column for materialized computed fields; virtual fields keep expression translation.
- **Tests/docs** -> decision: Postgres materialized test sets an unrelated row's stored column sentinel via raw SQL, updates linked task/user, asserts sentinel untouched and linked row fresh; add materialized filter/sort query assertions; docs data-engine/roadmap.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Avoid full table snapshot during Postgres targeted evaluation | Large table memory/read cost | Correctness/row-write incrementality now; snapshot elimination future | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
