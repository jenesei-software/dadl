# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: .gitignore, compose.tls.yaml, scripts/postgres-tls.sh, crates/dadl-data-postgres/tests/postgres_pool_tls.rs, docs/data-engine.md, docs/roadmap.md

Planning fingerprint: `sha256:c87fad56f6c0596a645dbb531c2776e816df11f260596e648ebda64dcf78e613`

Implementation fingerprint: `sha256:9576bb5f3a898032ebb09e6bdafb9519bac970284a527eb796c74b425feb3c27`

## Acceptance criteria

- [x] Reproducible TLS compose/cert script starts PostgreSQL TLS on localhost:55433 with postgres-owned keys and creates dadl_test - evidence: `bash scripts/postgres-tls.sh up` generated certs, populated volume, started healthy container, created database and printed env vars.
- [x] Env-gated integration test verifies verify-full with trusted CA works, require works, and verify-full without trusted CA fails AdapterFailure - evidence: live run with `DADL_TEST_TLS_DATABASE_URL=...55433...` and `DADL_TEST_TLS_CA_CERT=...ca.crt` passed; without env test skips cleanly.
- [x] Docs/roadmap updated; all checks pass - evidence: docs data-engine/roadmap; checks below.

## OpenSpec scenarios

### dadl-data-postgres-adapter

- [x] TLS verify-full integration test environment / Verify-full succeeds with trusted CA - evidence: live TLS test connects with VerifyFull+CA and reads schema_state; Require connects encrypted.
- [x] TLS verify-full integration test environment / Verify-full rejects untrusted server - evidence: live TLS test asserts VerifyFull without CA returns AdapterFailure; env-absent skip verified.

## Checks

- `bash scripts/postgres-tls.sh up`: healthy postgres:17-alpine TLS service on localhost:55433; cert DB created; env vars printed
- `DADL_TEST_TLS_DATABASE_URL=postgres://postgres:postgres@localhost:55433/dadl_test DADL_TEST_TLS_CA_CERT=<ca.crt> cargo test -p dadl-data-postgres --test postgres_pool_tls verify_full_tls_connects_with_ca_and_rejects_untrusted`: passed live
- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/website test`: 13 passed; build passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-postgres-tls-test-env --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Compose uses postgres:17-alpine (available image) with explicit named cert/data volumes; default DADL_TEST_DATABASE_URL DB remains ssl=off.

## Residual gaps

- CI TLS job wiring is optional; local/reproducible harness+test implemented. D-02 and remaining backlog remain.
