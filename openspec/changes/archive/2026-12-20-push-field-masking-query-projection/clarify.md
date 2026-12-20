# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Query API** -> decision: add `projection: Option<Vec<String>>` to `Query`, default None, builder `with_projection(Vec<String>)`; validate projection names exist and !is_computed/physical in memory validate_query and Postgres select_columns_projected; return InvalidQuery for unknown/computed.
- **Memory** -> decision: after filter/sort/page compute, clone items and retain fields in projection; computed evaluation/policy remains on full record before output projection. Default `get_projected` not needed for this change.
- **Postgres** -> decision: add `select_columns_projected(entity_model, projection)`; build_query uses it; row_to_record_projected decodes only selected columns in model field order; query_with_client uses projected decoder; full select_columns/row_to_record remain for get/load/mutation paths.
- **Runtime** -> decision: helper in api.rs computes projection when allowed_fields Some: allowed stored fields ∪ top-level root segment of each graph.external_inputs() that is a stored field on entity. Attach to storage query before policy; existing record_to_json_filtered masks output. Add query.projection in execute_query only; single get/create/update unchanged.
- **Tests/docs** -> decision: port_conformance memory projection test; postgres_conformance projection test; record_field_permissions SharedStorage records query projection and asserts member list/query projection excludes hidden status/secret but includes title/owner; docs/data-engine + docs/runtime + roadmap D-03 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Single-record SELECT projection | Minor per-request payload | Kept full for policy evaluation/masking; list/query pushdown covers primary query path | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
