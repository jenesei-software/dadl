# Tasks

## 1. Implementation

- [x] 1.1 Add `crates/dadl-data-postgres` to the workspace with `tokio`, `tokio-postgres`, `dadl-data`, `dadl-model`, `serde_json`, `sha2`, `uuid`; add `Deserialize` derives to `dadl-model` DTOs; verification: `cargo metadata --no-deps` lists `dadl-data-postgres` and model round-trip does not break existing tests.
- [x] 1.2 Implement `ddl.rs` with safe schema naming, identifier quoting, platform columns, MVP scalar/enum/reference column SQL, required/unique/default constraints, enum CHECK, FK ON DELETE RESTRICT, and create/add/drop table DDL; verification: unit tests cover all type/constraint mappings and quoting.
- [x] 1.3 Implement `sql.rs` with text-cast parameter encoding/decoding helpers, type casts, and parameterized filter/sort/limit/offset query builder; verification: unit tests cover filters, logical combinators, sort with `_id` tie-breaker, and pagination SQL.
- [x] 1.4 Implement `PostgresStorage::connect` with `tokio-postgres` NoTls connection task, idempotent `_dadl` bootstrap (`applications`, `model_versions`, `schema_objects`, `schema_migrations`, one-active index), app schema registration, active model cache, and `StoragePort` capabilities; verification: integration test connects and checks `_dadl` tables/isolation.
- [x] 1.5 Implement `StoragePort` schema_state and transactional apply_schema_plan with DDL execution, FK ordering, version/model metadata, schema_objects mapping, migration success/failure history, destructive opt-in, backfill rejection, from_version/to_version validation, and open-transaction rejection; verification: integration tests cover initial/additive/destructive/mismatch/backfill/open-transaction/metadata.
- [x] 1.6 Implement transactions, optimistic concurrency, CRUD validation/defaults, PostgreSQL SQLSTATE error mapping, delete-reference restriction, and unknown entity/field errors; verification: integration tests cover rollback/outside transaction/stale version/version increments/defaults/required/type/enum/unique/FK/unknown errors.
- [x] 1.7 Implement typed query validation and execution with parameterized filters/sorts/pagination and count/page SQL; verification: integration tests cover deterministic page + invalid query rejections.
- [x] 1.8 Add `crates/dadl-data-postgres/tests/postgres_conformance.rs` env-gated by `DADL_TEST_DATABASE_URL` covering all conformance scenarios; verification: test passes against local PostgreSQL container and skips cleanly without env.
- [x] 1.9 Add unit tests for `ddl.rs` and `sql.rs`; verification: `cargo test -p dadl-data-postgres --lib` passes without database.

## 2. Documentation

- [x] 2.1 Update `docs/data-engine.md` implementation status with `crates/dadl-data-postgres` details and remaining follow-ups (planner/backfill/pooling/TLS); verification: document names adapter crate, postgres driver, and status consistently with code.
- [x] 2.2 Update `README.md` Development section with the PostgreSQL integration test command using `DADL_TEST_DATABASE_URL`; verification: command matches test env variable and runs.

## 3. Verification

- [x] 3.1 Run code quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`; verification: all exit `0`.
- [x] 3.2 Run PostgreSQL integration tests against local Docker container (`DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`); verification: `cargo test -p dadl-data-postgres` passes all integration scenarios and `cargo metadata --no-deps` lists crate.
- [x] 3.3 Run SDD checks: `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
