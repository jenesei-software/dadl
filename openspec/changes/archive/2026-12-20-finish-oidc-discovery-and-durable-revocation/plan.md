# Plan

## Approach

1. Implement remote HTTP(S) fetch/discovery/cache and URL config validation in
   `crates/dadl-runtime/src/oidc.rs`; add native-tls dependency.
2. Add storage port revocation defaults + memory/PostgreSQL implementations; update
   runtime auth/refresh/revoke handlers to async storage checks/persistence.
3. Extend CLI/runtime config and add tests (HTTP discovery cache, restart durable
   revocation, PostgreSQL reconnect revocation).
4. Update docs/runtime.md, docs/roadmap.md.

## Affected files

- `crates/dadl-runtime/Cargo.toml`, `src/{oidc,access,api,runtime,security,main,lib}.rs`
- `crates/dadl-runtime/tests/security_api.rs`
- `crates/dadl-data/src/{port,memory}.rs`, `crates/dadl-data-postgres/src/storage.rs`,
  `crates/dadl-data-postgres/tests/postgres_conformance.rs`
- docs/runtime.md, docs/roadmap.md

## Documentation impact

- `docs/runtime.md`: discovery/JWKS URL/cache flags, durable storage revocation behavior.
- `docs/roadmap.md`: R-01 remote discovery/caching + durable revocation done; hosted redirect note.

## Decisions and alternatives

- Minimal blocking HTTP client avoids adding large HTTP stacks; native-tls is already
  a workspace dependency. Fetch is synchronous in auth path but cached and timeout
  bounded.
- Storage-backed revocation persists hash+jti in adapter transaction state/DB so
  replicas sharing PostgreSQL observe revocations; local/static sets remain fast checks.

## Compatibility, risks, rollback

- Defaults keep existing file/static/in-memory behavior; new fields additive; adapters
  without override remain compatible.
- Risk: synchronous fetch blocks request thread up to timeout; caching mitigates.
- Rollback: remove URL fetch/cache fields and storage revocation methods/handlers/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm web-runtime/website tests/build
- OpenSpec/SDD checks after verify.md
