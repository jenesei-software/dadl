# Tasks

## 1. Implementation

- [x] 1.1 Add PostgreSQL pool/TLS dependencies (`deadpool-postgres`, `postgres-native-tls`, `native-tls`, tokio `time`) and `PostgresOptions`/`PostgresTlsMode` option parsing/validation in `crates/dadl-data-postgres`; verification: `cargo test -p dadl-data-postgres --lib` covers defaults, bounds, TLS modes, and CA file errors.
- [x] 1.2 Replace the single client in `PostgresStorage` with a pooled connection manager, pinned transaction connection, checkout/recycle helpers, startup retry/backoff, and client-parameterized schema/CRUD helpers; keep `connect` compatible and add `connect_with_options`; verification: `cargo check -p dadl-data-postgres` and existing conformance tests with `DADL_TEST_DATABASE_URL` pass.
- [x] 1.3 Add env-gated PostgreSQL integration tests for pooled transactions/release and reconnect after backend termination (unique `application_name`); verification: `cargo test -p dadl-data-postgres --test postgres_pool_tls` passes with `DADL_TEST_DATABASE_URL`.
- [x] 1.4 Add shared `DatabaseOptionsArgs` resolution with clap env/flag precedence and wire it into `dadl-runtime` and `dadl dev`/seed connections with fail-fast validation; verification: config parser tests and binary invalid-option tests pass.
- [x] 1.5 Run full Rust quality gate (fmt, clippy, workspace tests with PostgreSQL env) and check existing frontend tests if any shared files changed; verification: all exit `0`.

## 2. Documentation

- [x] 2.1 Update `docs/data-engine.md` with `PostgresOptions` pool/TLS/reconnect behavior and remaining follow-ups; verification: documented options match implemented defaults and errors.
- [x] 2.2 Update `docs/runtime.md` and `README.md` with runtime/dev flags, environment variables, precedence/defaults, and invalid-config startup behavior; verification: flag/env names match `--help` and code.
- [x] 2.3 Rebuild website/check docs render if README/docs changed; verification: `pnpm --dir apps/website build` and tests pass (or note unaffected if not run).

## 3. Verification

- [x] 3.1 Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`; verification: all pass.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, strict OpenSpec change/all validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all pass.
