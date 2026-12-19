## MODIFIED Requirements

### Requirement: PostgreSQL connection and capabilities

`PostgresStorage` SHALL connect with `tokio-postgres` through a configurable connection
manager (TLS disabled by default, with configurable TLS modes and pooling), bind to an
`app_id`, bootstrap `_dadl`, and implement `StoragePort`. Its capabilities MUST
advertise transactions with isolation levels `ReadCommitted`/`RepeatableRead`/
`Serializable`, transactional DDL, JSON extension, all baseline filter operators,
sorting, pagination, optimistic concurrency, and additive/backfill/destructive schema
classes.

#### Scenario: Connect and capability report

- **WHEN** the adapter connects to PostgreSQL with a valid URL and app id
- **THEN** `capabilities()` reports the PostgreSQL support descriptor including additive, backfill, and destructive classes and the adapter is usable through `StoragePort`

## ADDED Requirements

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
