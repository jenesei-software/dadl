# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-data-postgres/**, crates/dadl-runtime/**, crates/dadl-cli/**, docs/data-engine.md, docs/runtime.md, README.md

Planning fingerprint: `sha256:fc88c8deb5bd385580f3a22973c1298996c1cd56242bcfd7dd43a35fa1d0acdc`

Implementation fingerprint: `sha256:d23d4abd4308b53478b1cd89e8270b99b75ed412b804f52796e50bff0af0c44b`

## Acceptance criteria

- [x] `PostgresStorage` uses a bounded connection pool with configurable size/timeouts and releases connections after commit/rollback; `connect` remains source-compatible - evidence: `PostgresOptions` defaults/bounds/validation in `options.rs`; `PostgresStorage` uses `deadpool-postgres` with `max_size`, `wait_timeout`, `create_timeout`, pinned `Option<Object>` transaction connection, and retains `connect(url, app_id)` delegating to defaults; `pooled_transaction_pins_and_releases_connection` passed with `pool_size = 1`, covering commit/rollback release, pinned reads, mutation outside transaction, and nested transaction rejection.
- [x] After PostgreSQL drops or restarts connections, a subsequent adapter operation succeeds with a fresh connection without recreating the runtime - evidence: `pool_reconnects_after_backend_termination` connects with a unique `application_name`, terminates the pooled backend through `pg_terminate_backend`, waits for it to disappear, then passes `schema_state`, transaction insert/commit, read, and query on the same `PostgresStorage`.
- [x] TLS modes `disable`, `require`, and `verify-full` plus optional CA certificate are validated and wired through `dadl-runtime` and `dadl dev` flags/environment variables - evidence: `PostgresTlsMode` parsing/display, native-tls connector construction with system roots + optional PEM CA, forced `SslMode::Require`/`Disable`, shared `DatabaseOptionsArgs` flattened into both binaries with clap env attributes; `--help` lists all five flags/env names; `tls_required_fails_instead_of_plaintext_fallback_on_non_tls_server` passes for both `require` and `verify-full` against local SSL-off PostgreSQL.
- [x] Invalid option values or unreadable/invalid CA files fail startup with a clear configuration error and non-zero exit - evidence: `options::tests::rejects_out_of_range_options` and `ca_certificate_requires_verify_full_and_readable_pem`; `dadl-runtime` binary tests `invalid_pool_size_flag_fails_before_connect_or_bind`, `invalid_pool_size_env_fails_before_connect`, `invalid_tls_mode_env_fails_before_connect`, `invalid_ca_certificate_fails_before_connect`, and `flags_override_invalid_env_pool_size`; `dadl-cli` tests `dev_invalid_pool_size_fails_before_ui_or_compose`, `dev_invalid_tls_mode_fails_before_compose`; runtime config resolver unit tests 3 passed.
- [x] Existing in-memory/PostgreSQL runtime and adapter tests, new integration tests, fmt/clippy, frontend regression checks (if affected), and SDD/OpenSpec checks pass - evidence: `cargo fmt --all -- --check` passed; `cargo clippy --workspace --all-targets -- -D warnings` passed; `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace` passed; website `pnpm --dir apps/website test` 10 passed and build passed (README/docs bundled updated).
- [x] `docs/data-engine.md`, `docs/runtime.md`, and `README.md` document the new configuration and behavior - evidence: data-engine adds `PostgresOptions` table/connection lifecycle/TLS semantics; runtime adds five flag rows, env precedence, pool/TLS section, updated limitations; README adds shared `DADL_DATABASE_*` flags/env examples and reconnect notes.

## OpenSpec scenarios

### dadl-data-postgres-adapter

- [x] PostgreSQL connection and capabilities / Connect and capability report - evidence: existing `postgres_adapter_conformance` passed (4 tests in `postgres_conformance`), plus `PostgresStorage::connect` default options unit/config coverage.
- [x] PostgreSQL pooled connection recycling and reconnect / Pooled connection recovers after PostgreSQL closes it - evidence: `pool_reconnects_after_backend_termination` passed; deadpool-postgres recycling checks closed clients and test proves fresh connection succeeds.
- [x] PostgreSQL pooled connection recycling and reconnect / Transaction connection is pinned and released - evidence: `pooled_transaction_pins_and_releases_connection` passed with pool size 1; commit/rollback release tested by subsequent operations.
- [x] PostgreSQL TLS configuration / TLS disable and invalid TLS configuration - evidence: default `connect`/`disable` conformance passed; unit tests validate mode parsing, CA-only-with-verify-full, missing CA, malformed PEM; binary tests validate invalid mode/CA fail before bind.
- [x] PostgreSQL TLS configuration / TLS required against a non-TLS server fails clearly - evidence: `tls_required_fails_instead_of_plaintext_fallback_on_non_tls_server` passed against SSL-off local PostgreSQL for `require` and `verify-full` (returns `AdapterFailure`, no fallback).
- [x] Runtime and demo PostgreSQL configuration / Runtime resolves pool and TLS options - evidence: `database_config::tests::resolves_defaults` and `resolves_explicit_pool_and_tls_flags` passed; `flags_override_invalid_env_pool_size` proves flag precedence over env; `--help` verified for both binaries.
- [x] Runtime and demo PostgreSQL configuration / Invalid database option fails startup - evidence: runtime/config_cli 5 passed and cli/config_cli 2 passed, asserting non-zero exit and clear stderr before listening/Compose.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed (all targets; includes `postgres_pool_tls` 3, `postgres_conformance` 4, `dadl-data-postgres` lib 15, `dadl-runtime` lib 5, `dadl-runtime` config_cli 5, `dadl-cli` config_cli 2)
- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed (`dist/index.html` + updated docs bundle)
- `cargo run -p dadl-runtime -- --help`: shows all five `--database-*` flags/env names
- `cargo run -p dadl-cli -- dev --help`: shows all five `--database-*` flags/env names
- `node scripts/check-change-size.mjs`: passed (1 change within 4 capabilities / 24 scenarios)
- `npx --yes @fission-ai/openspec@1.15.0 validate harden-postgres-storage --type change --strict --no-interactive`: valid
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: 32 passed
- `node scripts/sdd-state.mjs check`: passed after marking tasks complete with matching fingerprints

## Specification deviations

- None. The TLS handshake against a real TLS-enabled PostgreSQL server was not exercised because the local test database has `ssl=off`; both `require` and `verify-full` non-downgrade behavior is verified against that server, and connector/CA validation is unit-tested. Runtime request serialization remains explicitly out of scope per `clarify.md`.

## Residual gaps

- Real TLS-enabled PostgreSQL (`verify-full` CA/hostname handshake) integration environment, runtime concurrent storage sessions, SQL permission/computed pushdown, and workflow guards/audit remain follow-ups recorded in `clarify.md` and docs.
