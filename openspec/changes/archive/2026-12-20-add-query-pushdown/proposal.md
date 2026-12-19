## Goal

Push record-policy conditions and computed-field filters/sorts into query execution:
PostgreSQL evaluates them in SQL and the in-memory adapter evaluates them with parity,
so list/query totals and pagination are accurate without runtime fetch-all filtering.

## Context

Runtime list/query currently fetches all storage-matching rows in chunks and filters
record-level `where` policies in Rust before pagination. Computed fields are rejected in
query filters/sorts even though they are declared typed fields. This change extends the
logical query with a policy condition and allows computed fields in filters/sorts,
implemented by both adapters; the runtime passes the policy condition to storage and
stops fetch-all filtering.

## In scope / out of scope

### In scope

- Extend logical `Query` with optional `QueryPolicy` (`expression`, `actor_id`,
  `actor_role`) and ensure `Query::new`/builder defaults keep compatibility.
- Expose compiled expression AST from `dadl-expressions` for adapter translation;
  share expression environment helpers in `dadl-data`.
- Allow filters/sorts on computed fields in API query parsing, storage validation, and
  both adapters; validate literals against declared computed field types.
- PostgreSQL SQL translation for policy conditions and computed expressions: stored
  columns, computed-field dependencies, reference paths via correlated subqueries,
  actor/record_id parameters, arithmetic/comparison/boolean/conditional and supported
  functions (`lower/upper/length/concat/contains/startsWith/endsWith/abs/coalesce`), null
  equality semantics (`IS [NOT] DISTINCT FROM`), explicit NULL sort ordering, and
  parameterized queries.
- In-memory adapter parity: evaluate computed-field dependency graphs and policy
  conditions per record; filter, sort, count, and paginate identically.
- Runtime execute_query passes read-policy condition/actor to storage query; no
  runtime chunked fetch/filter; single-record policy and guard evaluation unchanged.
- Tests (in-memory and PostgreSQL) and docs updates.

### Out of scope

- Storage materialization of computed fields, computed-field writes, SQL pushdown for
  history/workflow audit queries, runtime storage concurrency, query planner indexes,
  arbitrary user-authored SQL, and new expression functions.

## Acceptance criteria

- [ ] API accepts filters/sorts on declared computed fields and rejects unknown/
  type-invalid values with `INVALID_QUERY`; stored-field behavior remains unchanged.
- [ ] Runtime list/query with a read `where` policy passes the condition to storage and
  returns only policy-matching totals/items with correct offset/limit slicing (no
  fetch-all filtering).
- [ ] In-memory and PostgreSQL adapters return matching results for computed filters/
  sorts (including computed dependencies and reference paths) and policy conditions.
- [ ] PostgreSQL executes policy/computed filtering, counting, sorting, and pagination
  in SQL with parameterized values and explicit null ordering.
- [ ] Existing workflow/audit/security/auth behavior, tests, fmt/clippy, frontend
  build/tests, and SDD/OpenSpec checks pass; docs updated.

## Capabilities

### New Capabilities

- `dadl-query-pushdown`: logical query policy/computed-field support and adapter
  pushdown parity in memory and PostgreSQL.

### Modified Capabilities

- `dadl-computed-field-policy`: replace v1 computed-filter/sort rejection with virtual
  computed field query pushdown semantics.
- `dadl-record-field-permissions`: clarify list/query `where` enforcement is pushed to
  storage before pagination/total while preserving denial semantics.

## Assumptions

- Policy evaluation errors/null comparisons in query pushdown fail closed per row
  (excluded from results); single-record `where` evaluation remains existing 403
  behavior. Runtime query with permissions still requires actor resolution before query.
- Reference paths expose `.id` as UUID text and target stored/computed fields through
  correlated subqueries; null references yield NULL so `assignee.id != null` works.
- Computed query expressions use the same declared field type for filter literal
  validation; computed fields remain virtual (not stored/written).
- Query policy expression is passed as source text plus actor UUID/role; adapters
  compile it with the active model's policy environment, returning `InvalidQuery` for
  invalid/non-boolean expressions.
- SQL NULL ordering matches memory `compare_values`: ASC nulls first, DESC nulls last.
