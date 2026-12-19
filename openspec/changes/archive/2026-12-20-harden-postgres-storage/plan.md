# Plan

## Approach

1. **Dependencies and options (`crates/dadl-data-postgres`)**:
   - add `deadpool-postgres` 0.15, `postgres-native-tls` 0.5, `native-tls` 0.2, and
     `tokio` feature `time` (workspace dependency additions where consistent);
   - add public `PostgresOptions` (`pool_size`, `connect_timeout_seconds`,
     `connect_retries`, `tls`, `ca_cert_path`) with `Default` (`8`, `10`, `3`,
     `Disable`, `None`), `PostgresTlsMode` (`Disable`, `Require`, `VerifyFull`) with
     `FromStr`/`Display`, and validation (`pool_size 1..=64`, timeout `1..=300`,
     retries `0..=20`, CA only valid with `VerifyFull`, CA must be readable PEM with a
     certificate). Validation errors use `DataError::AdapterFailure` with clear messages.
2. **Pooled connection manager**:
   - replace `client: tokio_postgres::Client` in `PostgresStorage` with
     `pool: deadpool_postgres::Pool`, `options: PostgresOptions`, and
     `transaction: Option<deadpool_postgres::Object>` (active manually-managed
     transaction connection); keep `active_model`, `in_transaction` derived from
     `transaction.is_some()` or equivalent.
   - build `deadpool_postgres::Manager` via `Manager::new(pg_config, NoTls)` for
     `Disable`, or `Manager::new(pg_config, MakeTlsConnector::new(connector))` for
     `Require` (danger-accept-invalid certs/hostnames) and `VerifyFull` (native-tls
     system roots + optional `Certificate::from_pem` root certificate); set pool
     `max_size`, checkout timeout/wait timeout from `connect_timeout_seconds`.
   - `PostgresStorage::connect(database_url, app_id)` calls
     `connect_with_options(database_url, app_id, PostgresOptions::default())`;
     `connect_with_options` validates options, creates the pool, then with bounded
     retry (`1 + connect_retries` attempts, 200ms exponential backoff capped 2s) acquires
     a connection, bootstraps `_dadl`, ensures the application, and loads the active
     model. Startup connection errors map to `DataError::AdapterFailure`.
   - add internal helper(s) to acquire a client: transaction methods use the pinned
     `transaction` object; other methods check out a pooled `Object`, release on drop,
     map pool/connection failures through `map_pg_error`/`DataError::AdapterFailure`.
     Refactor `apply_plan_ddl_and_metadata`, `apply_plan_inner`, `record_failed_migration`,
     `get_existing`, and CRUD helpers to accept the checked-out client (`&Client`) so
     nothing references a stored single client. Transaction `begin` checks out a
     connection and runs `BEGIN`, pinning it in `self.transaction`; `commit`/`rollback`
     run on that object then drop it back to the pool; mutation methods keep
     `require_transaction`; reads (`get`, `query`, `schema_state`) use the pinned
     transaction client when present, otherwise a fresh checkout. `apply_schema_plan`
     uses its own local checked-out connection for its DDL transaction and updates
     `active_model` only after commit.
   - pool recycle behavior: `deadpool-postgres` validates/replaces closed `Client`s; on
     checkout/query failures return `DataError::AdapterFailure`; the next operation gets
     a fresh pooled connection with no process restart.
3. **Runtime and CLI configuration**:
   - enable clap `env` feature on workspace `clap`; add shared
     `DatabaseOptionsArgs` (clap `Args`, `#[arg(long, env = "...")]` for all five
     options with `Option<T>` fields to distinguish explicit/env/default) in
     `crates/dadl-runtime/src/database_config.rs` or main module, exporting
     `resolve() -> Result<PostgresOptions, String>` that applies defaults and validates
     via `PostgresOptions::validate()`; keep `--database-url` behavior unchanged.
   - `dadl-runtime`: flatten `DatabaseOptionsArgs` in `Args`, resolve options before
     connecting, pass to `PostgresStorage::connect_with_options`, fail process with
     clear error before binding on invalid options.
   - `dadl-cli` `dev`: flatten `DatabaseOptionsArgs` in `Dev`, resolve options; use
     zero-retry/default probe for the Docker Compose reachability check, then pass
     resolved options to `connect_with_options` after compose; pass options to
     `seed_demo_actor` and all `PostgresStorage::connect_with_options` calls used by
     `dadl dev`; validate/prepare before compose/build so bad CA/pool/TLS config fails
     fast; keep `--database-url`/`DADL_DATABASE_URL` resolution unchanged.
   - ensure invalid enum/number flags and env parsed by clap fail before binding/starting
     compose; Clap `env` gives flag > env > default precedence.
4. **Tests**:
   - unit tests in `dadl-data-postgres` for defaults, range validation, TLS mode
     parsing/display, CA missing/malformed errors, `connect` default equivalence, and
     invalid options returning `AdapterFailure` before network connection.
   - env-gated integration tests (`tests/postgres_pool_tls.rs`) using existing
     `DADL_TEST_DATABASE_URL` skip pattern: pooled transaction commit/rollback and
     connection reuse/release; reconnect after terminating the adapter's backend via
     admin `pg_terminate_backend` filtered by unique `application_name` URL parameter;
     same behavior with a multi-connection pool; confirm default `connect` still passes
     existing conformance tests.
   - runtime/CLI config tests: unit/`Parser` tests for flags-vs-env-vs-default
     precedence and invalid values; binary-level tests invoking
     `CARGO_BIN_EXE_dadl-runtime` and `CARGO_BIN_EXE_dadl` with invalid options assert
     non-zero exit and clear stderr before binding (use a free/dummy port and dummy URL).
5. **Documentation**:
   - update `docs/data-engine.md` follow-ups/connection section with pool/TLS behavior;
   - update `docs/runtime.md` flags/env and startup validation behavior;
   - update `README.md` runtime/dev configuration notes and environment variable list.

## Affected files and modules

- `Cargo.toml`, `Cargo.lock`
- `crates/dadl-data-postgres/Cargo.toml`, `src/lib.rs`, `src/storage.rs`,
  `tests/postgres_pool_tls.rs` (and existing integration tests if helper updates needed)
- `crates/dadl-runtime/Cargo.toml`, `src/main.rs`, optionally new
  `src/database_config.rs`, `tests/config_cli.rs`
- `crates/dadl-cli/src/main.rs` (shared args resolution import)
- `docs/data-engine.md`, `docs/runtime.md`, `README.md`

## Documentation impact

- `docs/data-engine.md`: document `PostgresOptions`, pool size/timeout/retries, TLS
  modes/CA behavior, reconnect semantics, and remaining follow-ups.
- `docs/runtime.md`: document `dadl-runtime`/`dadl dev` flags, environment variables,
  precedence, defaults, and invalid-config startup errors.
- `README.md`: mention PostgreSQL pool/TLS configuration/env vars alongside existing
  demo/runtime commands.

## Decisions and alternatives

- **deadpool-postgres + postgres-native-tls** → maintained async pool and native TLS
  connector; `deadpool_postgres::Manager` erases connector type so one pool type serves
  all TLS modes; avoids hand-written pool/reconnect logic.
- **Keep StoragePort `&mut self` and runtime mutex** → small, backwards-compatible
  adapter change; concurrent request execution needs a separate storage-session design
  and is explicitly out of scope (`clarify.md`).
- **Manual BEGIN/COMMIT on pinned pooled Object** → avoids self-referential
  `tokio_postgres::Transaction` lifetimes while keeping existing transaction semantics.
- **Startup-only bounded retries** → recovers transient startup races without retrying
  in-flight transactional requests incorrectly; normal recovery relies on pool recycle.
- **Clap env attributes** → automatic flag > env > default precedence and consistent
  parse/validation errors for both binaries.
- **TLS `require` vs `verify-full`** → preserves local/self-signed usability and
  provides verified production mode; no plaintext downgrade.

## Compatibility, risks, and rollback

- **Compatibility:** `PostgresStorage::connect` signature and default local behavior
  remain; existing env-gated integration tests and `dadl dev` compose flow stay valid.
  `NoTls` default means existing PostgreSQL URLs without TLS work unchanged.
- **Risk: pool checkout/lifetime bugs around transactions** → keep one pinned `Object`
  for transaction duration; tests cover commit/rollback release, mutation outside
  transaction, and schema apply; use integration tests against real PostgreSQL.
- **Risk: deadpool/native-tls API or version mismatch** → pin crates in workspace,
  run `cargo check`/`cargo test` early; adapt Manager/Timeouts calls to 0.15 API.
- **Risk: reconnect test flakiness** → filter `pg_stat_activity` by unique
  `application_name`; poll briefly for termination; skip gracefully when
  `DADL_TEST_DATABASE_URL` unset.
- **Risk: CA parsing/verification differences across OS** → unit-test missing/malformed
  path; native-tls handles system roots; document platform trust store requirement.
- **Risk: `dadl dev` compose probe becoming slow** → probe uses zero retries; bound
  backoff and keep timeout configurable.
- **Rollback:** revert Cargo dependencies/options/pool refactor and CLI flags/docs;
  no schema/data migrations are introduced by this change.

## Open assumptions

- `clarify.md` assumptions apply: no runtime request concurrency, no real TLS test
  server in CI, pool metrics out of scope.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace` (PowerShell: `$env:DADL_TEST_DATABASE_URL = ...`)
- `cargo test -p dadl-data-postgres --test postgres_pool_tls`
- `cargo test -p dadl-runtime --test config_cli` (or equivalent test target name)
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
