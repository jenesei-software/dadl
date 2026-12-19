## Goal

Make the PostgreSQL Data Engine adapter production-ready with pooled connections,
automatic recovery from dropped connections, and configurable TLS, exposed consistently
through the storage library, `dadl-runtime`, and `dadl dev`.

## Context

`PostgresStorage` currently opens one `tokio_postgres::Client` with `NoTls` and keeps it
for the process lifetime. A dropped PostgreSQL connection, PostgreSQL restart, or
TLS-required deployment forces a runtime restart or cannot be supported at all. This is
the first slice of the production-runtime block: adapter transport hardening. Runtime
request concurrency, SQL permission/computed pushdown, and workflow guards/audit remain
separate follow-ups.

## In scope / out of scope

### In scope

- Configurable `PostgresStorage` connection options: pool size, connect timeout,
  transient-connect retry budget, and TLS mode (`disable`, `require`, `verify-full`)
  with optional CA certificate path.
- `PostgresStorage::connect_with_options` (and a compatible `connect` default using
  local-friendly settings) backed by an async connection pool.
- Automatic connection recovery: closed/broken pooled connections are discarded and
  subsequent storage operations acquire a fresh connection without restarting the
  process; transaction state stays pinned to one connection and rollback/commit release
  it back to the pool.
- Runtime and demo CLI exposure of pool/TLS settings through flags and environment
  variables, with validation and clear startup errors for invalid options or TLS setup.
- Integration tests against PostgreSQL (existing env-gated pattern) plus unit tests for
  option/TLS validation; documentation updates.

### Out of scope

- Changing the `StoragePort` transaction API or removing the runtime storage mutex for
  concurrent HTTP request execution (separate follow-up).
- SQL pushdown for record/field permissions or computed filter/sort/materialization.
- Workflow guard expressions and workflow audit/history.
- HTTP server TLS termination (handled by a reverse proxy), OIDC/JWKS, advanced pool
  metrics/telemetry, and multi-host failover.

## Acceptance criteria

- [ ] `PostgresStorage` uses a bounded connection pool with configurable size/timeouts
  and releases connections after commit/rollback; `connect` remains source-compatible.
- [ ] After PostgreSQL drops or restarts connections, a subsequent adapter operation
  succeeds with a fresh connection without recreating the runtime.
- [ ] TLS modes `disable`, `require`, and `verify-full` plus optional CA certificate are
  validated and wired through `dadl-runtime` and `dadl dev` flags/environment variables.
- [ ] Invalid option values or unreadable/invalid CA files fail startup with a clear
  configuration error and non-zero exit.
- [ ] Existing in-memory/PostgreSQL runtime and adapter tests, new integration tests,
  fmt/clippy, frontend regression checks (if affected), and SDD/OpenSpec checks pass.
- [ ] `docs/data-engine.md`, `docs/runtime.md`, and `README.md` document the new
  configuration and behavior.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dadl-data-postgres-adapter`: add pooled connection lifecycle, reconnect/recovery, TLS
  configuration, and runtime/CLI option exposure.

## Assumptions

- Default behavior stays local-development friendly: TLS `disable`, pool size 8,
  connect timeout 10 seconds, bounded startup connect retries (existing `dadl dev`
  compose retry behavior remains functional on top).
- `deadpool-postgres` with `postgres-native-tls`/`native-tls` is the preferred pool/TLS
  stack; exact crate versions are fixed in `plan.md`.
- Environment variables are `DADL_DATABASE_POOL_SIZE`, `DADL_DATABASE_CONNECT_TIMEOUT_SECONDS`,
  `DADL_DATABASE_CONNECT_RETRIES`, `DADL_DATABASE_TLS_MODE`, and `DADL_DATABASE_CA_CERT`.
- Runtime request serialization remains unchanged in this slice; the pool improves
  resilience and connection reuse and prepares for a later concurrent-session change.
