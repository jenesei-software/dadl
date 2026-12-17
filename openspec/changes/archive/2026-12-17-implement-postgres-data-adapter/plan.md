# Plan

## Approach

Add `crates/dadl-data-postgres` implementing `StoragePort` over `tokio-postgres`
(`NoTls`) and `tokio`, with pure DDL/SQL builders separated from I/O:

1. **`ddl.rs`** — pure SQL builders and unit tests:
   - identifier quoting and safe application schema naming;
   - scalar/enum/reference column definitions, platform columns, `required`/`unique`/
     `default` constraints, enum `CHECK`, FK with `ON DELETE RESTRICT`;
   - table creation / add-column / drop statements.
2. **`sql.rs`** — parameter casting helpers (`$n::text::<type>`), value encoding to
   text parameters and decoding from text casts, SQL filter/sort/page builder with
   parameterized literals and `_id` tie-breaker.
3. **`storage.rs`** — `PostgresStorage`:
   - `connect(database_url, app_id)` spawns `tokio-postgres` connection task, bootstraps
     `_dadl` schema/tables/indexes, registers/reads app schema name in
     `_dadl.applications`, and caches the active model from `_dadl.model_versions`;
   - `StoragePort` implementation: capabilities, `schema_state`, transactional
     `apply_schema_plan` with DDL/history/version activation, transaction lifecycle,
     CRUD with local validation/defaults and PostgreSQL constraint error mapping,
     optimistic `_version`, typed parameterized queries with `COUNT(*)` + page query;
   - maps SQLSTATE/connection errors to stable `DataError`.
4. **`dadl-model`** — add `Deserialize` derives to model structs/enums so active
   `model_json` can be read back; normalize `DefaultValue` strings by `field_type`
   when converting defaults in adapters.
5. **Tests**:
   - unit tests in `ddl.rs`/`sql.rs` for mapping and SQL generation;
   - integration conformance test in `crates/dadl-data-postgres/tests/postgres_conformance.rs`
     gated by `DADL_TEST_DATABASE_URL` (skips gracefully when unset), covering
     bootstrap/isolation, DDL mapping incl. FK/enum, schema apply/destructive opt-in/
     backfill/mismatch/open-transaction, transactions/rollback, stale version,
     constraints mapping, unknown entity/field, and query filtering/sort/pagination.
6. **Docs** — update `docs/data-engine.md` implementation status and README
   development command for PostgreSQL integration tests.

## Affected files and modules

- `Cargo.toml`: workspace member/dependencies (`tokio`, `tokio-postgres`).
- `crates/dadl-model/src/lib.rs`: add serde `Deserialize` derives.
- `crates/dadl-data-postgres/Cargo.toml`.
- `crates/dadl-data-postgres/src/{lib,ddl,sql,storage}.rs`.
- `crates/dadl-data-postgres/tests/postgres_conformance.rs`.
- `docs/data-engine.md`: PostgreSQL adapter status.
- `README.md`: PostgreSQL integration test invocation.

## Documentation impact

- `docs/data-engine.md`: update §9 implementation status to record
  `crates/dadl-data-postgres` and remaining follow-ups (planner/backfill/pooling/TLS).
- `README.md`: add the PostgreSQL integration test command using
  `DADL_TEST_DATABASE_URL`.

## Decisions and alternatives

- **tokio-postgres + tokio, NoTls** -> explicit SQL/DDL control and fits async
  `StoragePort`; chosen by architect. Alternative: sqlx rejected as heavier.
- **Adapter bound to single app id and single client connection** -> matches
  `StoragePort` per-app semantics and transactional lifecycle; pooling/reconnect are
  follow-ups.
- **Transactions via SQL `BEGIN`/`COMMIT`/`ROLLBACK`** -> avoids self-referential
  `Transaction<'_>` borrowing `Client` while keeping port async methods.
- **Text parameter casts (`$n::text::<type>`)** -> parameterized safe SQL while keeping
  logical DTOs and avoiding chrono/decimal driver feature dependencies; reads cast
  columns to text and decode by field type.
- **Platform schema/table metadata** -> `_dadl` schema created idempotently; app schema
  name generated deterministically and stored in `_dadl.applications`; one active model
  version enforced by partial unique index.
- **Schema apply atomic** -> DDL + metadata writes run inside PostgreSQL transaction;
  failure rolls back DDL and records a failed migration row separately.

## Compatibility, risks, and rollback

- **Risk: SQL identifier injection** -> DADL/model names validated; always quote
  identifiers and parameterize literals; schema names sanitized/length-safe.
- **Risk: PostgreSQL error mapping drift** -> central `map_pg_error` matches SQLSTATE
  codes and integration tests assert `ConstraintViolation` kinds.
- **Risk: partial DDL on failure** -> apply runs inside a transaction; rollback on any
  error; failure migration recorded after rollback; active version untouched.
- **Risk: integration tests require PostgreSQL** -> env-gated tests skip when
  `DADL_TEST_DATABASE_URL` unset; local Docker Postgres used for verification.
- **Rollback:** remove new crate/workspace deps and `dadl-model` Deserialize derives;
  existing `dadl-data`/CLI behavior remains unchanged.

## Open assumptions

- References `clarify.md`: TLS/pooling, schema planner/backfill engine, stable IDs,
  computed fields, and permissions remain follow-ups.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` (with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`)
- `cargo test -p dadl-data-postgres` against local PostgreSQL container
- `cargo metadata --no-deps` lists `dadl-data-postgres`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
