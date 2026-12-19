# Tasks

## 1. Implementation

- [x] 1.1 Expose expression AST (`ast` types + `CompiledExpression::ast`) and extend logical `Query` with `QueryPolicy`/`with_policy`; verification: expression/data tests compile and existing query tests pass.
- [x] 1.2 Add shared expression environment/evaluation helpers and in-memory computed/policy query pushdown with parity semantics; update computed-field tests; verification: `cargo test -p dadl-data` passes.
- [x] 1.3 Update runtime query parsing to accept typed computed fields and `execute_query` to pass `QueryPolicy` to storage without fetch-all filtering; verification: runtime tests pass.
- [x] 1.4 Implement PostgreSQL SQL expression translator and integrate policy/computed filter/sort SQL, params, null ordering, and validation; verification: PostgreSQL adapter/runtime integration tests pass.
- [x] 1.5 Add memory/PostgreSQL parity and runtime policy-pushdown/paging tests, including reference paths, dependencies, invalid expressions/literals, and null ordering; verification: workspace tests with PostgreSQL env pass.
- [x] 1.6 Update docs (`data-engine`, `runtime`, `language`, README) and rebuild/test website; verification: website tests/build pass and docs match behavior.

## 2. Documentation

- [x] 2.1 Update `docs/data-engine.md`, `docs/runtime.md`, `docs/language.md`, and `README.md`; verification: documented query/computed/policy behavior matches tests/API.

## 3. Verification

- [x] 3.1 Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, strict OpenSpec validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all pass.
