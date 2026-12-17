## Goal

Implement the first PostgreSQL storage adapter, `dadl-data-postgres`, realizing the
provider-neutral `StoragePort` from `dadl-data` against real PostgreSQL using
`tokio-postgres` and `tokio`. The adapter bootstraps the `_dadl` platform schema,
creates an isolated application schema, executes schema plans with real DDL,
implements transactional CRUD/queries with PostgreSQL constraints and optimistic
concurrency, maps provider errors to the stable logical taxonomy, and passes
conformance tests against a real PostgreSQL instance.

## Context

`docs/data-engine.md` defines the normative Data Engine storage contract and hybrid
PostgreSQL mapping. `implement-data-engine-port` (archived) implemented the logical
port DTOs, `StoragePort`, and `InMemoryStorage` in `crates/dadl-data` with no database
driver dependency.

This change adds the first real adapter crate `crates/dadl-data-postgres` using
`tokio-postgres` + `tokio` (chosen for explicit SQL/DDL control and fit with the async
`StoragePort`). PostgreSQL 17 is available locally via Docker for conformance tests
(`postgres://postgres:postgres@localhost:55432/dadl_test`); tests remain env-gated via
`DADL_TEST_DATABASE_URL` so environments without PostgreSQL still compile/run unit
tests.

## In scope / out of scope

### In scope

- New workspace crate `crates/dadl-data-postgres` with `PostgresStorage` implementing
  `StoragePort` using `tokio-postgres` (no TLS, `NoTls`) and `tokio`.
- Connection setup `PostgresStorage::connect(database_url, app_id)` and `_dadl`
  platform schema bootstrap (`applications`, `model_versions`, `schema_objects`,
  `schema_migrations`, one-active-version index).
- Application isolation: one schema per app, platform-generated schema name stored in
  `_dadl.applications`.
- Schema-plan application with real PostgreSQL DDL:
  - reserved platform columns `_id uuid PRIMARY KEY`, `_version bigint NOT NULL DEFAULT 1`,
    `_extra jsonb NOT NULL DEFAULT '{}'::jsonb`;
  - MVP scalar type mapping, `required`/`unique`/`default`, enum `text + CHECK`,
    references as UUID FKs with `ON DELETE RESTRICT`;
  - additive `CreateEntity`/`AddField`, destructive `DropField`/`DropEntity` only with
    explicit `allow_destructive`, backfill rejected with `UnsupportedCapability`;
  - model version rows with model hash/JSON/status/active, schema-object logical-to-
    physical mapping, migration success/failure history, active version activation
    only after success, and `SchemaConflict` while a record transaction is open.
- Transactional CRUD/query behavior through `StoragePort`:
  - BEGIN/COMMIT/ROLLBACK, mutation-without-transaction failure, optimistic concurrency
    via `_version`;
  - validation/defaults/constraints with stable `ConstraintViolation` kinds mapped
    from PostgreSQL SQLSTATE (unique, foreign key, not null, check);
  - typed filtering/sorting/pagination with deterministic `_id` tie-breaker and
    parameterized SQL.
- `dadl-model` derives `Deserialize` so active `model_json` can be loaded from
  `_dadl.model_versions`.
- Integration conformance tests against real PostgreSQL via `DADL_TEST_DATABASE_URL`
  (skipping gracefully when unset) plus unit tests for DDL/SQL/error mapping.
- Documentation update in `docs/data-engine.md` for PostgreSQL adapter status.

### Out of scope

- Connection pooling/reconnect policy, TLS, auth beyond PostgreSQL URL credentials.
- Automatic schema planner diff engine and backfill transformation executor
  (`SchemaPlan` DTO is applied as supplied; backfill remains unsupported).
- Explicit rename-stable identifiers in the language.
- Expression/Dependency engines, computed-field evaluation/materialization.
- Permissions/row-level filtering, workflows, HTTP API, UI Runtime.
- Multi-application orchestration beyond one adapter instance bound to one app id.
- JSONB `_extra` typed querying/indexing.

## Acceptance criteria

- [ ] Workspace includes `crates/dadl-data-postgres`; `cargo metadata --no-deps` lists it and `cargo test --workspace` passes.
- [ ] `PostgresStorage::connect(url, app_id)` connects to PostgreSQL, bootstraps `_dadl` idempotently, registers the app schema name in `_dadl.applications`, and loads any active model version.
- [ ] `PostgresStorage` implements `StoragePort` and advertises PostgreSQL capabilities (transactions, isolation levels, transactional DDL, JSON extension, filter operators, sort, pagination, optimistic concurrency, additive/destructive schema classes).
- [ ] Applying an initial/additive schema plan creates application tables with mapped columns, platform columns, constraints, enum checks, and foreign keys; records applied migration and activates the model version.
- [ ] Destructive schema plan is rejected with `MigrationRequired` and never activates the target version unless `allow_destructive: true`; backfill is rejected with `UnsupportedCapability`; `from_version` mismatch is rejected with `MigrationRequired`; schema apply while a transaction is open fails with `SchemaConflict`.
- [ ] Transactions isolate writes, rollback discards them, mutation outside a transaction fails with `AdapterFailure`, and stale `_version` returns `ConcurrencyConflict` without overwriting.
- [ ] CRUD enforces defaults/required/type/enum/unique/foreign-key/delete-restrict behavior with stable `ConstraintViolation` kinds mapped from PostgreSQL errors, and unknown entity/field errors remain stable logical errors.
- [ ] Typed queries validate fields/operators/pagination, execute parameterized SQL, apply filters/sorts/pagination deterministically with `_id` tie-breaker, and return correct `total`.
- [ ] `_dadl.schema_objects` records logical-to-physical mappings for entities/fields and `_dadl.schema_migrations` records applied/failed attempts with plan hash.
- [ ] Integration conformance tests pass against local PostgreSQL at `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`.
- [ ] `docs/data-engine.md` records PostgreSQL adapter implementation status and remaining follow-ups.
- [ ] Existing deterministic tests, clippy/fmt, and SDD checks remain green.

## Capabilities

### New Capabilities

- `dadl-data-postgres-adapter`: PostgreSQL `StoragePort` implementation behavior: connection/bootstrap, capabilities, transactions, CRUD constraints, optimistic concurrency, queries, and error mapping.
- `dadl-data-postgres-schema`: PostgreSQL-specific `_dadl` metadata, isolation, DDL mapping, schema-plan application, migration history, and model activation behavior.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- `tokio-postgres` + `tokio` is the driver/runtime choice (confirmed by architect).
- Local verification PostgreSQL runs in Docker at `localhost:55432` with
  `postgres/postgres` and database `dadl_test`; tests skip integration assertions when
  `DADL_TEST_DATABASE_URL` is unset.
- TLS is not required for the local adapter slice (`NoTls`).
- One `PostgresStorage` instance is bound to one `app_id`; its application schema name
  is platform-generated and stored in `_dadl.applications`.
- Adding `Deserialize` to `dadl-model` DTOs is an allowed supporting change.
