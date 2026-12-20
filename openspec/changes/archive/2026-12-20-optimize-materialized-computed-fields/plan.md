# Plan

## Approach

1. Add reverse-reference affected-set evaluation helper in dadl-data expression API.
2. Switch memory/PostgreSQL mutation refresh to targeted seeds; keep migration full
   recompute; remove delete recompute.
3. Use materialized physical columns in PostgreSQL SQL filter/sort/path translation.
4. Extend tests (affected-only sentinel, materialized query pushdown) and docs.

## Affected files

- `crates/dadl-data/src/{expression,lib,memory}.rs`
- `crates/dadl-data-postgres/src/{storage,sql,sql_expr}.rs`
- `crates/dadl-data-postgres/tests/postgres_conformance.rs`
- `docs/data-engine.md`, `docs/roadmap.md`

## Documentation impact

- `docs/data-engine.md` §8.4.3/§8.4.4/§8.4.5: incremental invalidation and stored-column pushdown implemented.
- `docs/roadmap.md`: D-02 note updated; remaining snapshot/read-cost optimization only.

## Decisions and alternatives

- Reverse reference BFS is conservative and complete for nested reference chains;
  traversing intermediate entities without materialized fields still finds downstream
  dependents.
- Targeted Postgres evaluation still loads table rows to evaluate expressions; only
  affected rows are updated. Avoiding snapshot load is a future performance follow-up.

## Compatibility, risks, rollback

- No external API/model change; semantics identical with fewer writes and column reads.
- Risk: reflection of stale manually corrupted columns if writes bypass adapter; adapters
  keep writes transactional/fresh.
- Rollback: restore full recompute calls and expression translation; remove helper/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm web-runtime/website tests/build
- OpenSpec/SDD checks after verify.md
