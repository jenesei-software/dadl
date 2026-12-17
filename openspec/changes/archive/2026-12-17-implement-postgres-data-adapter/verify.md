# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-model/**, crates/dadl-data-postgres/**, docs/data-engine.md, README.md

Planning fingerprint: `sha256:87d08516929f2d7ed8896d3cff7280b8714501fe37cf3477f1f5c5bc3040c7d1`

Implementation fingerprint: `sha256:079bb5374ad80ff24c1592e9547ab9cf14e02fd16cf45ef9cb11eaad0a26925a`

## Acceptance criteria

- [x] Workspace includes `dadl-data-postgres`; metadata lists it and workspace tests pass - evidence: `cargo metadata --no-deps` reports packages `dadl-model,dadl-parser,dadl-analyzer,dadl-data,dadl-data-postgres,dadl-cli`; `cargo test --workspace` with `DADL_TEST_DATABASE_URL` passed 60 tests.
- [x] `PostgresStorage::connect` connects, bootstraps `_dadl` idempotently, registers app schema name, loads active model - evidence: `PostgresStorage::connect` in `storage.rs`; integration test verified `_dadl` tables (`applications, model_versions, schema_migrations, schema_objects`) and `_dadl.applications.schema_name == storage.schema_name()`.
- [x] `PostgresStorage` implements `StoragePort` and advertises PostgreSQL capabilities - evidence: `impl StoragePort for PostgresStorage`; integration test asserted transactions, transactional DDL, JSON extension, sort, pagination, optimistic concurrency, Additive/Destructive classes (not Backfill); code advertises ReadCommitted/RepeatableRead/Serializable and all filter operators.
- [x] Initial/additive schema plan creates mapped tables/columns/constraints/indexes and activates model version - evidence: integration test inspected `information_schema.columns` for `_id uuid`, `_version bigint`, `_extra jsonb`, `title text`, `priority bigint`, `assignee uuid`; `pg_constraint` verified FK `confdeltype='r'` and enum CHECK; additive v2 applied `severity` default `normal` to existing row and activated version 2.
- [x] Destructive rejected without opt-in, backfill rejected, version mismatch rejected, open transaction `SchemaConflict` - evidence: integration test asserted `MigrationRequired` + failed history + active v2 + column still present for destructive without opt-in, then applied with `allow_destructive: true` and activated v3 with column removed; `UnsupportedCapability` for backfill; `MigrationRequired` for `from_version=99`; `SchemaConflict` for schema apply during open transaction.
- [x] Transactions isolate/rollback, mutation outside transaction fails, stale version conflicts without overwrite - evidence: integration test asserted `AdapterFailure` for insert without transaction, rollback removed `Temp` role (total roles 1), stale update failed `ConcurrencyConflict` and stored role stayed version 2 with `Owner`.
- [x] CRUD enforces defaults/required/type/enum/unique/FK/delete restrict and stable logical errors - evidence: integration test asserted default `status=active`, priority default 1, `NotNull` missing name, `Check` wrong priority type and undeclared enum, PG `Unique` duplicate email, PG `ForeignKey` missing role and delete-referenced role, `NotFound` unknown entity, `SchemaConflict` unknown field.
- [x] Typed queries validate and execute parameterized SQL deterministically with correct total - evidence: integration test filtered `priority >= 1`, `title IN (a,b,c)`, `assignee IS NULL`, sorted `priority/title` with `_id` tie-breaker, page limit/offset; first page total 3 titles `["a","c"]`, second query total 4; invalid field/entity/literal/limit/sort returned `InvalidQuery`.
- [x] `_dadl.schema_objects` and `_dadl.schema_migrations` record mappings and history - evidence: integration test queried `_dadl.schema_objects` for active logical mappings (`entity:issue -> issue`, `field:issue.title -> title`); `schema_state` returned applied/failed migration records with versions, statuses, plan hashes; `_dadl.model_versions` model JSON loaded back via `dadl-model` Deserialize.
- [x] Integration conformance tests pass against local PostgreSQL - evidence: Docker container `dadl-postgres` PostgreSQL 17.12 on localhost:55432; `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test -p dadl-data-postgres` passed 10 unit + 1 conformance test; full workspace with env passed 60 tests; without env integration test skips gracefully.
- [x] `docs/data-engine.md` records PostgreSQL adapter status and remaining follow-ups - evidence: `docs/data-engine.md` §9 updated to list `crates/dadl-data-postgres`, `tokio-postgres`/`tokio`, implemented port/DDL/schema behavior, and remaining pooling/TLS/planner/backfill follow-ups; `README.md` Development section documents `DADL_TEST_DATABASE_URL` integration command.
- [x] Existing tests, fmt/clippy, and SDD checks remain green - evidence: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (with PG env), `openspec validate --all --strict`, `check-change-size.mjs`, and `sdd-state.mjs check` all passed.

## OpenSpec scenarios

### dadl-data-postgres-adapter

- [x] PostgreSQL connection and capabilities / Connect and capability report - evidence: integration test calls `PostgresStorage::connect(&url, &app_id)`, checks `capabilities()` flags/schema classes, and runs further port operations.
- [x] PostgreSQL transactions and optimistic concurrency / Rollback and mutation outside transaction - evidence: integration test asserts outside-transaction insert returns `AdapterFailure`; transaction insert of `Temp` role followed by rollback leaves total roles 1.
- [x] PostgreSQL transactions and optimistic concurrency / Stale version conflicts and version increments - evidence: integration test updates role 1->2, stale expected-1 update returns `ConcurrencyConflict`, stored row remains version 2 `Owner`; issue extra JSON and default fields round-trip.
- [x] PostgreSQL CRUD validation and constraint mapping / Defaults required type enum validation - evidence: integration test asserts enum default status `active`, issue priority default 1, missing name `NotNull`, wrong priority string `Check`, undeclared enum `Check`.
- [x] PostgreSQL CRUD validation and constraint mapping / Unique foreign key and delete restrict mapping - evidence: integration test asserts duplicate email `ConstraintViolation{Unique}`, missing role reference `ConstraintViolation{ForeignKey}`, referenced role delete `ConstraintViolation{ForeignKey}` with role still present.
- [x] PostgreSQL CRUD validation and constraint mapping / Unknown entity and field errors - evidence: integration test asserts `NotFound { id: None }` for entity `ghost` and `SchemaConflict` for field `ghost`.
- [x] PostgreSQL typed queries / Deterministic filtered sorted page - evidence: integration test query on issues verifies total 3, limit 2, offset 0, items `["a","c"]`; second page query verifies total 4 and 2 items.
- [x] PostgreSQL typed queries / Invalid query rejected - evidence: integration test asserts `InvalidQuery` for unknown field, limit 0, limit > 1000, type mismatch literal, unknown sort field, and unknown entity.

### dadl-data-postgres-schema

- [x] `_dadl` bootstrap and application isolation / Bootstrap and isolated app schema - evidence: integration test queried `information_schema.tables` for `_dadl` exact table list and `_dadl.applications.schema_name == storage.schema_name()`; application tables exist in the app schema (`information_schema.columns` filtered by `table_schema = schema`).
- [x] PostgreSQL DDL mapping / Initial DDL creates mapped columns and constraints - evidence: integration test checked column names/types for platform and MVP fields, FK `ON DELETE RESTRICT` (`confdeltype='r'`), and enum CHECK constraint count.
- [x] Safe schema-plan application and metadata / Initial and additive plans apply and activate - evidence: integration test applies initial plan (applied migration/hash, model v1 active, schema_objects mappings), then additive v2 `severity` default `normal`; `schema_state` shows active version 2 and 2 migrations.
- [x] Safe schema-plan application and metadata / Destructive plans require explicit opt-in - evidence: integration test tries destructive v3 without opt-in -> `MigrationRequired`, failed migration record, active v2, priority column exists; retries with `allow_destructive: true` -> applied, active v3, priority column removed.
- [x] Safe schema-plan application and metadata / Backfill and validation failures are rejected - evidence: integration test asserts `UnsupportedCapability` for Backfill plan, `MigrationRequired` for mismatched `from_version`, and `SchemaConflict` for apply during open transaction; active version stays 3 and failed migrations recorded.
- [x] Safe schema-plan application and metadata / Schema state returns active model and history - evidence: integration test asserted `schema_state` returns active `ApplicationModel` version 3 after destructive apply and migration history containing applied and failed records with versions/hashes.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` (with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`): passed 60 tests total (analyzer 11, CLI 9, data unit 2, data conformance 17, postgres unit 10, postgres conformance 1, model 2, parser 8)
- `cargo test -p dadl-data-postgres`: passed (10 unit + 1 PostgreSQL conformance)
- `cargo test --workspace` without `DADL_TEST_DATABASE_URL`: passed; PostgreSQL test skips gracefully
- `cargo metadata --no-deps`: lists `dadl-data-postgres`
- Docker PostgreSQL `dadl-postgres`: PostgreSQL 17.12 on `localhost:55432`, database `dadl_test`
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget (4 capabilities, 24 scenarios)`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None.

## Residual gaps

- None for this change. Connection pooling/reconnect/TLS, automatic schema-planner diff/backfill execution, explicit rename-stable IDs, Expression/Dependency engines, and permissions remain follow-ups per `docs/data-engine.md` §9 and `clarify.md`.
