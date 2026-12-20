# dadl-data-postgres-adapter Specification

## Purpose

Define the PostgreSQL `StoragePort` implementation behavior for connection/capabilities,
transactions, CRUD constraints, optimistic concurrency, typed queries, and error mapping.

## Requirements

### Requirement: PostgreSQL connection and capabilities

`PostgresStorage` SHALL connect through a configurable `tokio-postgres` pool (TLS
disabled by default), bind to an `app_id`, bootstrap `_dadl`, and implement
`StoragePort`. Its capabilities MUST advertise transactions with `ReadCommitted`/
`RepeatableRead`/`Serializable` isolation, transactional DDL, JSON extension, all
baseline filter operators, sorting, pagination, optimistic concurrency, and
additive/backfill/destructive schema classes.

#### Scenario: Connect and capability report

- **WHEN** the adapter connects to PostgreSQL with a valid URL and app id
- **THEN** `capabilities()` reports the PostgreSQL support descriptor including additive, backfill, and destructive classes and the adapter is usable through `StoragePort`

### Requirement: PostgreSQL transactions and optimistic concurrency

Mutations SHALL run inside an explicit PostgreSQL transaction (`BEGIN`/`COMMIT`/
`ROLLBACK`). Mutations outside a transaction MUST fail with `AdapterFailure`; rollback
MUST discard writes. Updates/deletes MUST enforce expected `_version`: mismatch returns
`ConcurrencyConflict` with the stored row unchanged; matching update MUST increment
`_version`. Platform UUID `_id`, `_version`, and opaque JSON `_extra` MUST round-trip.

#### Scenario: Rollback and mutation outside transaction

- **WHEN** a transaction writes and rolls back, or a mutation runs without a transaction
- **THEN** rolled-back writes are absent and the outside-transaction call returns `AdapterFailure`

#### Scenario: Stale version conflicts and version increments

- **WHEN** an update/delete uses a stale expected version, or a matching update succeeds
- **THEN** stale calls fail with `ConcurrencyConflict` without overwriting, and matching update increments `_version` while preserving/updating `_extra`

### Requirement: PostgreSQL CRUD validation and constraint mapping

CRUD SHALL validate records against the active model (defaults, required, type, enum)
and map PostgreSQL constraint failures to `ConstraintViolation` kinds: unique -> `Unique`,
foreign-key/delete-referenced -> `ForeignKey`, not-null -> `NotNull`, check -> `Check`.
Unknown entity MUST return `NotFound`; unknown field MUST return `SchemaConflict`.

#### Scenario: Defaults required type enum validation

- **WHEN** records are inserted with omitted defaults, missing required values, wrong types, or undeclared enum values
- **THEN** defaults are stored and invalid values return the corresponding `ConstraintViolation` kinds

#### Scenario: Unique foreign key and delete restrict mapping

- **WHEN** PostgreSQL rejects duplicate unique values, missing FK targets, or deletion of referenced rows
- **THEN** the adapter returns `ConstraintViolation` with `Unique` or `ForeignKey` kind mapped from provider errors

#### Scenario: Unknown entity and field errors

- **WHEN** CRUD names an undeclared entity or field
- **THEN** the adapter returns `NotFound` for unknown entity and `SchemaConflict` for unknown field

### Requirement: PostgreSQL typed queries

`query` SHALL validate fields, operators, and page limits, translate filters/sorts/page
to parameterized SQL over stored columns, append `_id` tie-breaker, and return `Page`
with deterministic items, total, limit, and offset. Invalid queries MUST return
`InvalidQuery` before SQL execution.

#### Scenario: Deterministic filtered sorted page

- **WHEN** a valid typed query filters, sorts, and paginates stored records
- **THEN** results match the filter in deterministic sort then `_id` order with correct total and pagination metadata

#### Scenario: Invalid query rejected

- **WHEN** a query names an unknown field/entity, invalid literal, invalid operator, or invalid pagination
- **THEN** the adapter returns `InvalidQuery` without executing SQL

### Requirement: PostgreSQL pooled connection recycling and reconnect

`PostgresStorage` SHALL use a bounded connection pool configured by `PostgresOptions`
with pool size, connect timeout, and transient connect retry count. Non-transaction
operations MUST acquire a pooled connection and return it afterward; a transaction MUST
pin one pooled connection until commit or rollback releases it. Closed or broken
connections MUST be discarded so a later operation obtains a fresh connection without
recreating storage.

#### Scenario: Pooled connection recovers after PostgreSQL closes it

- **WHEN** PostgreSQL terminates or drops the adapter's idle connection and the next storage operation runs
- **THEN** the adapter discards the closed connection, acquires a fresh one, and the operation succeeds without reconnecting `PostgresStorage`

#### Scenario: Transaction connection is pinned and released

- **WHEN** a transaction begins, performs writes, and commits or rolls back, or a mutation runs outside a transaction
- **THEN** all transactional writes use the same pinned connection, commit/rollback releases it to the pool, and outside-transaction mutations return `AdapterFailure`

### Requirement: PostgreSQL TLS configuration

`PostgresStorage` SHALL support TLS modes `disable` (default), `require`, and
`verify-full`, with an optional CA certificate path for `verify-full`. TLS MUST NOT
silently downgrade to plaintext. Invalid TLS modes or unreadable/malformed CA
certificates MUST fail startup with a clear error before serving requests.

#### Scenario: TLS disable and invalid TLS configuration

- **WHEN** `disable` connects against local PostgreSQL, or the adapter receives an invalid mode or missing/unreadable/malformed CA certificate
- **THEN** `disable` uses `NoTls` and connects normally, while invalid mode or CA fails with a clear configuration error before runtime startup completes

#### Scenario: TLS required against a non-TLS server fails clearly

- **WHEN** `require` or `verify-full` connects to a server without valid TLS (`require` encrypts without certificate checks, `verify-full` verifies certificate and hostname using system roots plus optional CA)
- **THEN** the connection fails with an adapter/connection error instead of silently falling back to plaintext

### Requirement: Runtime and demo PostgreSQL configuration

`dadl-runtime` and `dadl dev` SHALL expose PostgreSQL pool/TLS configuration through CLI
flags and matching `DADL_DATABASE_*` environment variables. Explicit flags MUST take
precedence over environment values and defaults; invalid values MUST fail startup
non-zero with a clear configuration error.

#### Scenario: Runtime resolves pool and TLS options

- **WHEN** runtime starts with defaults, environment variables, or flags `--database-pool-size`, `--database-connect-timeout-seconds`, `--database-connect-retries`, `--database-tls-mode`, `--database-ca-cert` (env `DADL_DATABASE_POOL_SIZE`, `DADL_DATABASE_CONNECT_TIMEOUT_SECONDS`, `DADL_DATABASE_CONNECT_RETRIES`, `DADL_DATABASE_TLS_MODE`, `DADL_DATABASE_CA_CERT`)
- **THEN** the adapter receives the resolved `PostgresOptions` with flags overriding environment variables and environment overriding defaults

#### Scenario: Invalid database option fails startup

- **WHEN** runtime or `dadl dev` receives an invalid pool size, timeout, retry count, TLS mode, or unreadable CA path
- **THEN** startup fails with a clear configuration error and non-zero exit without binding the HTTP port

### Requirement: TLS verify-full integration test environment

The repository SHALL provide a reproducible TLS-enabled PostgreSQL environment
(`compose.tls.yaml` + openssl cert script) and an env-gated integration test using
`DADL_TEST_TLS_DATABASE_URL`/`DADL_TEST_TLS_CA_CERT`. With trusted CA, `verify-full`
MUST connect and perform storage operations over verified TLS; `require` MUST connect
encrypted; `verify-full` without a trusted CA MUST fail with `AdapterFailure` instead of
falling back to plaintext.

#### Scenario: Verify-full succeeds with trusted CA

- **WHEN** the TLS PostgreSQL service is started and the integration test connects with `PostgresTlsMode::VerifyFull` plus the generated CA path
- **THEN** connection/schema state succeeds over verified TLS (and `require` also succeeds)

#### Scenario: Verify-full rejects untrusted server

- **WHEN** the same TLS server is connected with `VerifyFull` but no CA certificate
- **THEN** connection fails with `AdapterFailure` and no plaintext fallback occurs; test skips without TLS env

### Requirement: CI TLS verify-full coverage

Repository CI MUST run the PostgreSQL TLS harness (`scripts/postgres-tls.sh up`) and
the env-gated `verify_full_tls_connects_with_ca_and_rejects_untrusted` test with
`DADL_TEST_TLS_DATABASE_URL`/`DADL_TEST_TLS_CA_CERT`, tearing down compose resources
even on failure.

#### Scenario: CI executes TLS test env

- **WHEN** the rust CI job runs on GitHub Actions
- **THEN** it starts the TLS PostgreSQL service, executes the verify-full/require/untrusted test successfully, and runs TLS compose teardown

### Requirement: PostgreSQL shared rate-limit buckets

PostgreSQL adapter SHALL bootstrap `_dadl.rate_limits` keyed by `(app_id, bucket_key)`
and implement `take_rate_limit` with an atomic token-bucket upsert/update using
`clock_timestamp()` refill, clamping to capacity and consuming only when at least one
token is available.

#### Scenario: Postgres bucket shared across sessions

- **WHEN** independent PostgreSQL adapter sessions share app_id and call take_rate_limit with capacity/refill
- **THEN** tokens are shared atomically, extra concurrent/sequential calls deny without penalty, and refill allows later calls

### Requirement: PostgreSQL transaction advisory maintenance locks

PostgreSQL adapter SHALL implement `try_acquire_maintenance_lock` in the active
transaction using `pg_try_advisory_xact_lock(hashtext(app_id), hashtext(lock_name))`,
returning false when held elsewhere without blocking and releasing on commit or
rollback.

#### Scenario: Postgres maintenance lock exclusivity

- **WHEN** one PostgreSQL session acquires an app maintenance lock in a transaction, a second session requests the same lock, and the first rolls back
- **THEN** the second receives false while the first is active and true after the first transaction ends

### Requirement: PostgreSQL adoption metadata and index renames

PostgreSQL adapter SHALL apply entity/field id adoption without dropping data,
transfer `_dadl.schema_objects.logical_id` from old to new ids, and rename reference
indexes deterministically on stable-id entity/field renames (including combined
entity+field renames).

#### Scenario: Adopt ids and rename reference indexes on PostgreSQL

- **WHEN** a PostgreSQL schema created with name-derived ids is migrated to explicit ids and a reference-bearing entity/field is renamed with stable ids
- **THEN** data remains queryable, schema_objects rows show new logical ids without dropped rows for adoption, and reference index names reflect the new entity/field names
