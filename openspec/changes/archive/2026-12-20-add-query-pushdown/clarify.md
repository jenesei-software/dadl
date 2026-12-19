# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Query policy contract** -> decision: add `QueryPolicy { expression, actor_id: Option<Uuid>, actor_role: Option<String> }` and `Query.policy: Option<QueryPolicy>` with `with_policy`; `StoragePort::query` validates/compiles policy with the active model policy environment and requires boolean result. Runtime list/query constructs policy from `authorization.policy.condition` and actor; no chunked fetch loop remains.
- **Policy failure semantics** -> decision: invalid/non-boolean policy expression returns `DataError::InvalidQuery`; per-record evaluation errors/null comparisons fail closed by excluding that row during list/query pushdown. Single-record read/update/delete/history policy evaluation remains existing runtime behavior (403 on false/error).
- **Computed query API** -> decision: query parser uses declared field type for both stored and computed fields; `InvalidQuery` for unknown fields or wrong literal types; computed fields remain non-writable. Sorting/ordering operator restrictions still reject boolean/reference fields.
- **Expression exposure** -> decision: make `dadl-expressions::ast` types public and add `CompiledExpression::ast(&self) -> &Expr`; adapters compile expressions themselves with shared environment helpers in `dadl-data` (computed env: entity stored/reference fields + computed field types; policy env adds `actor {id, role}` and `record_id`).
- **SQL translation** -> decision: `dadl-data-postgres/src/sql_expr.rs` translates AST to parameterized PostgreSQL. Main table alias `__base`; stored scalar fields are qualified columns; reference `.id` becomes UUID text column; reference target fields use correlated subqueries with generated aliases; computed fields inline compiled expressions with cycle guard; actor/record_id become parameters/base `_id::text`. Equality uses `IS [NOT] DISTINCT FROM` for DADL null semantics; final WHERE coalesces boolean to FALSE; ASC uses `NULLS FIRST`, DESC `NULLS LAST`. Params: literals/actor values pushed as text parameters (`$n::text`) or safe numeric/boolean literals; count uses base WHERE params, page shares base params plus sort expression params.
- **Functions translated** -> decision: arithmetic `+ - * / %` (division numeric cast), unary `-`/`!`, comparisons, `&&`/`||` (`AND`/`OR`), conditional `CASE WHEN`, `lower`, `upper`, `length` (`char_length::bigint`), `concat` via `||`, `contains` (`strpos>0`), `startsWith` (`starts_with`), `endsWith` (`right(...)=...`), `abs`, `coalesce`. Same expression language only; no new functions.
- **Memory parity** -> decision: add `dadl-expressions`/`dadl-dependencies` deps to `dadl-data`; implement in-memory computed evaluation per query using dependency graph (mirroring runtime references/null-shaped objects), filter/sort with computed DataValues, and policy expression eval per record with actor/record_id; null sort matches Postgres via compare_values + explicit ordering. Computed eval errors return `AdapterFailure`; policy eval failure excludes row.
- **Tests/docs** -> decision: update existing computed-field query rejection tests to expect support; add memory/Postgres parity tests for computed filters/sorts, policy pushdown pagination/counts, reference paths, null ordering, invalid expressions/literals; runtime tests verify QueryPolicy usage indirectly via filtered list/query results and paging; update `docs/data-engine.md`, `docs/runtime.md`, `docs/language.md` computed/query rules and README; rebuild website docs.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Query performance/index planning | Large-table latency | SQL pushdown correctness only; no index planner | architect |
| Computed materialized views | Write/read performance | Still virtual, no materialization | architect |
| SQL edge-case expression parity | Rare error semantics | MySQL? No; Postgres/memory tests cover supported subset | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
