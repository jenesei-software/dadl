# Plan

## Approach

1. Add TLS options/identity validation, TlsListener in serve, main delegate.
2. Add StoragePort::take_rate_limit + Postgres table/implementation; runtime shared
   middleware config and validation.
3. Tests for TLS and shared limiter; docs/roadmap.

## Affected files

- `Cargo.toml`, `Cargo.lock`, `crates/dadl-runtime/Cargo.toml`
- `crates/dadl-runtime/src/{security,runtime,main,api? no security.rs}`
- `crates/dadl-data/src/port.rs`, `crates/dadl-data-postgres/src/storage.rs`
- `crates/dadl-runtime/tests/{runtime_api,postgres_runtime}.rs`,
  `crates/dadl-data-postgres/tests/postgres_conformance.rs`
- `docs/runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/runtime.md`: TLS flags/cert requirements and shared limiter flag/table behavior.
- `docs/roadmap.md`: R-02 complete.

## Decisions and alternatives

- native-tls PKCS#8 avoids adding rustls/axum-server; custom TlsListener integrates
  directly with axum::serve and connection info.
- Postgres single-statement CTE token bucket avoids app-level locks and penalty on
  denied requests; local fallback keeps custom adapters compatible.

## Compatibility, risks, rollback

- Additive flags/defaults; plain HTTP default unchanged unless cert+key both set;
  shared flag opt-in errors without Postgres/rps.
- Risk: handshake errors ignored per connection; TLS listener has no plain HTTP
  fallback by design.
- Rollback: remove flags/listener/port method/table/middleware/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env (TLS/shared tests included)
- pnpm tests/build
- OpenSpec/SDD checks after verify.md
