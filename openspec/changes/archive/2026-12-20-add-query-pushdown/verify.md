# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-expressions/**, crates/dadl-data/**, crates/dadl-data-postgres/**, crates/dadl-runtime/**, docs/data-engine.md, docs/runtime.md, docs/language.md, README.md

Planning fingerprint: `sha256:e9b79532ef005fbbac78d4deca0521866d9be818ccfa4e78168d7407c252a480`

Implementation fingerprint: `sha256:effd31d91f792e10a75de53eb4a9e4f1aa829e3bd7cde07e27ef49042c924a24`

## Acceptance criteria

- [x] API accepts filters/sorts on declared computed fields and rejects unknown/type-invalid values with `INVALID_QUERY`; stored-field behavior unchanged - evidence: `json.rs` query field lookup allows computed fields with declared-field literal validation; runtime computed query test asserts `display` filter/sort success and wrong-type `display` filter returns `INVALID_QUERY`; data/postgres tests assert wrong-type computed literals rejected and stored-field tests still pass.
- [x] Runtime list/query with a read `where` policy passes the condition to storage and returns only policy-matching totals/items with correct offset/limit slicing (no fetch-all filtering) - evidence: `api.rs::execute_query` constructs `QueryPolicy` from policy condition/actor and calls `storage.query` once; chunked fetch loop removed; `record_field_permissions` test passed with policy list/query/paging; memory/Postgres query pushdown tests assert policy-filtered totals/paging.
- [x] In-memory and PostgreSQL adapters return matching results for computed filters/sorts (including computed dependencies and reference paths) and policy conditions - evidence: `dadl-data/tests/query_pushdown.rs` and `postgres_query_pushdown.rs` both pass with identical computed/reference/policy/null-ordering assertions; computed fields test updated and passing.
- [x] PostgreSQL executes policy/computed filtering, counting, sorting, and pagination in SQL with parameterized values and explicit null ordering - evidence: `sql_expr.rs` AST translator + `sql.rs` alias/params/policy WHERE/computed filter-sort; SQL unit tests assert qualified columns, params, `NULLS LAST/FIRST`; PostgreSQL integration test passes filter/sort/policy against real DB.
- [x] Existing workflow/audit/security/auth behavior, tests, fmt/clippy, frontend build/tests, and SDD/OpenSpec checks pass; docs updated - evidence: full workspace tests passed with PostgreSQL env; fmt check and clippy passed; website 10 tests + build passed; docs updated.
- [x] Docs updated - evidence: `docs/data-engine.md`, `docs/runtime.md`, `docs/language.md`, `README.md` updated for query policy/computed pushdown, null ordering, validation, and removed obsolete rejection/no-pushdown notes.

## OpenSpec scenarios

### dadl-query-pushdown

- [x] Query policy condition pushdown / Policy pushdown filters before pagination - evidence: memory test `actor.role/member` policy returns total 1 and paged result; Postgres test policy query asserts total 1; admin policy query asserts total 3 with `limit=2 offset=1` returning 2 items.
- [x] Query policy condition pushdown / Invalid policy expression rejected - evidence: memory and Postgres tests assert non-boolean policy expression returns `DataError::InvalidQuery`.
- [x] Computed field query filters and sorts / Computed filter and sort in memory and PostgreSQL - evidence: both parity tests filter `doubled`, `display`, null `assignee_name`, sort `doubled` desc and `assignee_name` asc with null ordering, and assert matching ids/totals/paging.
- [x] Computed field query filters and sorts / Computed query validation - evidence: wrong-typed computed filter returns `InvalidQuery` in memory/Postgres and runtime API; computed write rejection (`SCHEMA_CONFLICT`) and no-column tests remain passing.
- [x] Runtime list/query policy integration / Runtime list uses storage policy pushdown - evidence: `record_field_permissions` list/query assertions pass after runtime switched to `QueryPolicy`; runtime computed query API test returns computed-filtered result with storage query.

### dadl-computed-field-policy

- [x] Computed field filter and sort pushdown / Computed filters and sorts are pushed down - evidence: memory and PostgreSQL adapter tests + runtime computed query lifecycle test pass.
- [x] Computed field filter and sort pushdown / Computed query validation and virtual storage - evidence: computed virtual/no-column and write rejection tests pass; invalid literal tests pass.

### dadl-record-field-permissions

- [x] Record-level condition enforcement / List and query filter records before pagination - evidence: `record_field_permissions` test passes; memory/Postgres policy query tests assert totals/paging.
- [x] Record-level condition enforcement / Forbidden record access denied - evidence: existing single-record policy tests in `record_field_permissions` pass unchanged (403 without mutation).

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (including new `query_pushdown`, `postgres_query_pushdown`, updated computed-field/conformance checks)
- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-query-pushdown --type change --strict --no-interactive`: valid
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after marking tasks complete with matching fingerprints

## Specification deviations

- None. Policy query evaluation failures fail closed per row during list/query pushdown as documented; single-record policy/guard semantics remain unchanged. Expression subset is the existing expression language (no new functions).

## Residual gaps

- Query performance/index planning, computed field materialization, and runtime concurrent storage sessions remain follow-ups; field `fields` allowlists remain runtime checks/masking.
