# Plan

## Approach

1. **Expression AST and logical query contract**:
   - make `dadl-expressions::ast` public (`Expr`, `LiteralValue`, `UnaryOp`, `BinaryOp`),
     add `CompiledExpression::ast(&self) -> &Expr`.
   - add `QueryPolicy { expression, actor_id: Option<Uuid>, actor_role: Option<String> }`
     and `Query.policy: Option<QueryPolicy>` + `Query::with_policy` (defaults None so
     existing constructors remain compatible); export from `dadl-data`.
2. **Shared expression environments and in-memory query evaluation**:
   - add `dadl-expressions` and `dadl-dependencies` deps to `dadl-data`.
   - add `crates/dadl-data/src/expression.rs` with public env builders
     (`computed_environment`, `policy_environment`) matching analyzer field/reference
     typing, ExprValue<->DataValue conversion, and an in-memory evaluator that computes
     entity computed fields (compiled per query/entity via `DependencyGraph`), resolves
     references with null-shaped objects/depth/cycle guards, evaluates policy conditions
     (actor/record_id/per-row), and converts to DataValue.
   - memory `query`: validate query allows computed fields; build computed values per
     record; apply policy condition (exclude on false/error); evaluate filter over stored
     + computed fields; sort over stored + computed fields with id tie-breaker; paginate.
3. **Runtime query integration**:
   - `json.rs`: allow computed fields in filter/sort parsing and validation using
     declared `field_type`; keep ordering restriction for boolean/reference; update error
     messages.
   - `api.rs::execute_query`: when read authorization has a policy condition, construct
     `QueryPolicy` from policy source and actor (id/role) and call `storage.query` once;
     remove chunked fetch-all + in-memory `evaluate_record_policy` filtering for
     list/query. Keep single-record/history/update/delete policy evaluation and workflow
     guards unchanged.
4. **PostgreSQL SQL translation**:
   - add `crates/dadl-data-postgres/src/sql_expr.rs` with `SqlTranslator` over AST,
     model/schema/entity/alias, params, actor id/role, record id base column, computed
     recursion set:
     - paths: stored scalar columns, reference `.id` as `col::text`, reference nested
       target field via correlated subquery, computed field inlining via compiled AST,
       `actor.id`/`actor.role` params, `record_id` as `__base."_id"::text`;
     - literals (string params, numeric/boolean literals, NULL), unary/binary/conditional/
       function translations with DADL null equality (`IS [NOT] DISTINCT FROM`), division
       numeric cast, final WHERE `COALESCE(..., FALSE)`;
     - validate/translate policy expression (boolean required) and computed expressions.
   - refactor `sql.rs::build_query` to accept `model: &ApplicationModel`, use main table
     alias `__base`, include policy WHERE, allow computed field filter/sort via translator,
     preserve parameterized filters, share base params (`count_params`) and page params
     (`params` includes sort expression params), add explicit `NULLS FIRST/LAST` for sorts.
   - update `storage.rs` validate_query/query_field_model to allow computed fields and
     pass model to build_query; call SQL builder with `count_params`/`params`.
5. **Tests**:
   - update `dadl-data/tests/computed_fields.rs` to expect computed filter/sort support;
     add dependency/reference computed filter/sort and null-ordering tests.
   - add runtime tests for computed query filters/sorts and read-policy pushdown
     pagination/total; update any tests expecting computed query rejection.
   - add PostgreSQL integration tests (env-gated) for computed filter/sort with
     dependencies/references, reference-path policy condition with actor/record_id,
     totals/paging, null ordering; update sql unit tests for new SQL/alias expectations.
6. **Docs/website**:
   - update `docs/data-engine.md` query policy/computed evaluation/SQL pushdown and
     follow-ups; `docs/runtime.md` computed query support and policy pushdown (remove
     no-SQL-pushdown notes); `docs/language.md` computed query rules if mentioned;
     `README.md` feature note; rebuild/test website.

## Affected files and modules

- `crates/dadl-expressions/src/lib.rs`, `src/ast.rs`, `src/compiler.rs`
- `crates/dadl-data/Cargo.toml`, `src/lib.rs`, `src/query.rs`, `src/expression.rs`,
  `src/memory.rs`, `src/port.rs`, `tests/**`
- `crates/dadl-runtime/src/api.rs`, `src/json.rs`, `tests/**`
- `crates/dadl-data-postgres/src/sql.rs`, `src/sql_expr.rs`, `src/storage.rs`, `tests/**`
- `docs/data-engine.md`, `docs/runtime.md`, `docs/language.md`, `README.md`

## Documentation impact

- `docs/data-engine.md`: query policy/computed-field query contract, in-memory/PostgreSQL
  pushdown behavior, null ordering, follow-up updates.
- `docs/runtime.md`: computed filter/sort acceptance, policy where pushdown for
  list/query, remove "no SQL predicate pushdown"/rejection limitations.
- `docs/language.md`: computed fields in filters/sorts allowed with declared type;
  policy query pushdown semantics.
- `README.md`: mention policy/computed query pushdown.

## Decisions and alternatives

- Pass policy source + actor via `QueryPolicy` → avoids coupling runtime/expression
  compiled types into data port; adapters own translation/execution and keep Postgres
  SQL pushdown.
- Expose AST from expressions → reuse parser/type-checker and single expression semantics
  for SQL translation; alternative duplicate parser is error-prone.
- Shared env helpers in `dadl-data` → both adapters compile identical environments
  matching analyzer; avoids adding analyzer dependency to data crates.
- Correlated subqueries for reference paths → avoids complex join planning and keeps
  deterministic single-query SQL; acceptable for current scale.
- In-memory computed evaluation via DependencyGraph → parity with runtime computed
  semantics (dependencies, null-shaped references, cycles/depth guards).

## Compatibility, risks, and rollback

- **Compatibility:** `Query` new field defaults None via `Query::new`; existing callers
  using struct literal are only runtime execute_query (rewritten) and tests; storage
  filters/sorts on stored fields keep behavior. Existing computed-field rejection tests
  intentionally updated to new accepted behavior.
- **Risk: SQL/expression semantic drift (nulls, division, functions)** → unit/integration
  parity tests across memory and PostgreSQL for supported operators/functions and null
  ordering; explicit casts and IS DISTINCT semantics.
- **Risk: SQL parameter numbering between count/page/sort** → separate `count_params`
  and page `params` with shared base indices; tests assert counts and paging.
- **Risk: reference subquery alias/self-reference** → generated aliases per depth and
  qualified base alias `__base`; tests cover reference chains/self-ish paths.
- **Risk: memory computed eval cost/complexity** → compile computed graphs once per query
  entity, evaluate per row; acceptable for conformance/test workloads, Postgres handles
  SQL pushdown.
- **Rollback:** remove QueryPolicy and AST exposure, restore runtime chunk filtering and
  computed rejection, revert docs/tests; no schema/data migration.

## Open assumptions

- `clarify.md` decisions apply; query performance/index planning and materialization stay
  out of scope.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`
- `pnpm --dir apps/website test` and `pnpm --dir apps/website build`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
