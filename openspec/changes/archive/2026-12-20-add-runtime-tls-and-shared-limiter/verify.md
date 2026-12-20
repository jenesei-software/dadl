# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-runtime/Cargo.toml, crates/dadl-runtime/src/{runtime,main,security}.rs, crates/dadl-runtime/tests/{tls_runtime.rs,postgres_runtime.rs}, crates/dadl-runtime/tests/fixtures/**, crates/dadl-data/src/port.rs, crates/dadl-data-postgres/src/storage.rs, crates/dadl-data-postgres/tests/postgres_conformance.rs, docs/{runtime,roadmap}.md

Planning fingerprint: `sha256:87f0ba70c0548a611935130be296c8642bcd66ab064142d51bb1c9c99e2c2c72`

Implementation fingerprint: `sha256:715ad656c2c0d1d8dbe612c0818c3b383ab8cc10f481d7221397412eb17e1859`

## Acceptance criteria

- [x] TLS options/validation and TlsListener serve: HTTPS request succeeds, missing-key and missing-key-file configs fail startup with Config error - evidence: `tls_runtime_serves_https_and_rejects_bad_config` passed (native-tls client GET /health over TLS 200/status ok).
- [x] StoragePort::take_rate_limit + Postgres `_dadl.rate_limits` atomic shared bucket with refill/no-penalty; runtime `--rate-limit-shared` validates rps+Postgres and middleware uses storage lease - evidence: `postgres_shared_rate_limit_is_shared_between_runtime_instances` passed: first runtime 200, immediate second 429 RATE_LIMITED, after 1.1s 200.
- [x] Bootstrap table list updated (`rate_limits`) and CLI flags docs updated - evidence: postgres_conformance bootstrap test passed; runtime flags/docs updated.

## OpenSpec scenarios

### dadl-runtime-security

- [x] Optional HTTP TLS termination / HTTPS runtime serves requests and rejects bad config - evidence: tls_runtime test passed.
- [x] Shared storage-backed rate limiter / Two runtime instances share rate limit - evidence: postgres_runtime shared limiter test passed.

### dadl-data-port-api

- [x] Optional shared rate-limit bucket operation / Shared bucket refills and denies without penalty - evidence: Postgres shared limiter runtime test sequence asserts deny then refill allow; storage implementation uses CASE only subtracts when >=1.

### dadl-data-postgres-adapter

- [x] PostgreSQL shared rate-limit buckets / Postgres bucket shared across sessions - evidence: two PostgresStorage-backed runtimes share bucket; all workspace tests pass.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test`: 10 passed; build passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- OpenSpec strict validate/archive, `check-change-size`, `sdd-state check`: passed

## Specification deviations

- TLS listener supports HTTPS only when enabled (no simultaneous plain HTTP port); certificates are read at startup into a validated native-tls identity and require restart for rotation.

## Residual gaps

- TLS certificate hot reload/rotation remains optional future extension.
