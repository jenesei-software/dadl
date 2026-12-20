# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Model** -> decision: `FieldModel.materialized: bool` with `#[serde(default, skip_serializing_if = "is_false")]`; helpers `is_materialized_computed()`, `has_physical_column()`.
- **Analyzer** -> decision: allow `materialized` key on computed fields via `validate_bool_property`; non-computed `materialized` emits `DADL_INVALID_CONSTRAINT` at `entities.<entity>.fields.<field>.materialized`.
- **Capabilities** -> decision: add `materialized_computed_fields: bool` (memory/postgres true, test stubs preserving false default); adapters check target model in `apply_schema_plan`.
- **Planner** -> decision: physical field set uses `has_physical_column`; materialized computed AddField uses Backfill+FillNulls (works for new and virtual->materialized); materialized->virtual is Destructive DropField; type changes existing classification.
- **Recompute** -> decision: add `dadl_data::evaluate_materialized_fields(model, tables)` computing all computed values for all entities with materialized fields; adapters recompute all rows after insert/update/delete/migration in transaction and write changed materialized columns (Postgres updates columns without bumping version for cross-record recompute).
- **Runtime JSON** -> decision: record JSON `fields` omits computed fields (including materialized); `computed` remains expression-derived.
- **Tests/docs** -> decision: add analyzer/model/planner/memory tests and PostgreSQL test; update docs/data-engine.md, docs/roadmap.md, relevant specs after archive.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Incremental cross-record recompute performance | Large tables | Full deterministic recompute in transaction for correctness; indexing/planning optimization is future | architect |
| Stored column use in query pushdown | Query perf | Existing expression pushdown remains; stored column optional per design | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
