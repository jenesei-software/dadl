# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Pool/TLS stack** -> decision: `deadpool-postgres` 0.15 for pooling, `postgres-native-tls` 0.5 + `native-tls` 0.2 for TLS; use `NoTls` for `disable` and `MakeTlsConnector` for `require`/`verify-full`; `deadpool_postgres::Manager` erases the TLS connector type so one pool type covers all modes.
- **Defaults** -> decision: `pool_size = 8`, `connect_timeout_seconds = 10`, `connect_retries = 3` retries after the initial attempt with exponential backoff starting at 200ms capped at 2s; TLS mode `disable`. `PostgresStorage::connect` preserves current default behavior and uses these defaults.
- **Option validation** -> decision: pool size must be in `1..=64`; timeout must be in `1..=300` seconds; retries must be in `0..=20`; TLS mode accepts `disable`, `require`, `verify-full` case-insensitively; CA certificate path is valid only with `verify-full`, must be a readable PEM file with at least one certificate, and otherwise fails startup with an explicit configuration error.
- **TLS semantics** -> decision: `require` encrypts but accepts invalid certificates/hostnames (libpq-compatible convenience for self-signed servers); `verify-full` uses system roots plus the optional CA certificate and verifies hostname. TLS is never silently downgraded to plaintext; handshake/verification failures surface as `AdapterFailure`.
- **Connection lifecycle** -> decision: `PostgresStorage` holds a `deadpool_postgres::Pool`; non-transaction calls checkout a pooled connection per operation; an active transaction holds a checked-out `Object` with manual `BEGIN`/`COMMIT`/`ROLLBACK` and drops it after commit/rollback; `apply_schema_plan` uses its own checked-out connection for its migration transaction. Closed pooled connections are discarded by the pool and replaced on next checkout. Pool checkout waits use the configured connect timeout and map to `DataError::AdapterFailure`.
- **Startup retries** -> decision: default connection retries happen only while establishing the startup connection/bootstrap; normal runtime operations rely on pool recycling rather than retrying in-flight transactions. Existing `dadl dev` Docker Compose fallback remains: the initial reachability probe uses zero retries so an unreachable database triggers compose quickly, then post-compose connection uses resolved retry options.
- **CLI/env precedence** -> decision: explicit Clap flags override env variables (`DADL_DATABASE_*`) which override defaults; env parsing errors and invalid flag values fail before runtime binds or `dadl dev` starts PostgreSQL/building UI. `dadl dev` and `dadl-runtime` share the same option semantics. Connection URL remains `--database-url`/`DADL_DATABASE_URL`/demo default.
- **Testing** -> decision: unit tests cover `PostgresTlsMode` parsing, options validation, CA loading errors, and CLI/env resolution (binary helper tests); env-gated PostgreSQL integration tests cover pooled transactions, connection termination/reconnect using a unique `application_name` URL parameter, and invalid-option startup failure; existing conformance tests continue to run with defaults.
- **Documentation** -> decision: update `docs/data-engine.md` (adapter follow-ups/connection options), `docs/runtime.md` (flags/env), and `README.md` (runtime/demo examples and env table note).
- **Runtime concurrency** -> decision: this slice keeps the existing runtime storage mutex and `StoragePort` `&mut self` transaction API; request-level concurrency/storage session redesign is a separate follow-up change. Pooling still delivers reconnect, bounded connection reuse, and TLS now.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Real TLS PostgreSQL integration environment | End-to-end verify-full handshake | Unit/config tests plus non-downgrade handshake behavior; optional env-gated TLS test remains follow-up | architect |
| Runtime concurrent request execution | Throughput/serialization | Explicit out-of-scope follow-up | architect |
| Pool metrics/health endpoint | Observability | Out of scope; startup/log errors only | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
