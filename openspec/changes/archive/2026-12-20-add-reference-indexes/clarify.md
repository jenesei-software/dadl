# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **DDL helper** -> decision: add `pub fn reference_index_name(entity, field) -> String`? Use existing private `constraint_name("idx", &[entity, field])`; `pub fn create_reference_index_sql(schema, entity, field) -> String` returns `CREATE INDEX IF NOT EXISTS schema."idx_..." ON schema."entity" ("field")`. Include in `create_table_sql`: return `CREATE TABLE ...; CREATE INDEX ...` statements joined `;` for every non-computed FieldType::Reference with target Some. Include in `add_column_sql`: if reference+target some append `; CREATE INDEX ...`. Storage `apply_plan_inner` AlterField: after match at end, if target field is Reference+target some, execute create_reference_index_sql idempotently (covers type/target changes; existing index remains IF NOT EXISTS); RenameField/RenameEntity index names remain old but index still valid; optional later. Ensure `ddl.rs` tests maybe update expected strings.
- **Test** -> decision: add `postgres_reference_columns_have_indexes` in postgres_conformance.rs: unique app, model with role/name and user/role reference; apply initial; raw query `SELECT indexdef FROM pg_indexes WHERE schemaname=$1 AND tablename='user'`; assert any indexdef contains `(role)` or `("role")`? Postgres `pg_indexes.indexdef` uses `CREATE INDEX ... ON schema.user USING btree (role)`; check contains `(role)`. Then v2 add reference field `manager` to user (self-ref? target user maybe self-ref; FK self ref allowed; or add entity profile; simpler add field `role2` reference role via plan v2? Planner add field ref target role; apply; check index on role2). Could keep initial only; spec scenario added reference field -> add v2 test.
- **Docs/roadmap** -> decision: docs/data-engine §5 DDL mapping mention automatic reference column indexes; §8/limitations field masking optional; roadmap D-03 mark reference indexes done, field-mask pushdown optional.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Field-masking pushdown SELECT list | Optional perf/privacy | Runtime masking remains; follow-up | architect |
| Index rename on column/table rename | Naming only | Index remains valid; deterministic name after rename may be old | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
