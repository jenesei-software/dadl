# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/src/security.rs, api.rs, runtime.rs, main.rs, crates/dadl-cli/src/main.rs, crates/dadl-runtime/tests/security_api.rs, docs/runtime.md, docs/roadmap.md

Planning fingerprint: `sha256:3de6884d8495f70b58451f28e8720d15c80b634fb37c749a944be6969ce17214`

Implementation fingerprint: `sha256:9eadd0a5d69dcac13f6e2b55c531f40b83ebd1706b0757bf2f4ad8e3c83d4f65`

## Acceptance criteria

- [x] `SecurityOptions.dev_token` validation and runtime/cli `--dev-token`/`DADL_DEV_TOKEN` wiring - evidence: `Runtime::new` rejects empty token; runtime arg/env; CLI dev reads env; docs updated.
- [x] Enabled dev endpoints with token require matching Authorization Bearer and return 401 UNAUTHENTICATED otherwise; disabled remains 404; no-token local mode unchanged - evidence: `dev_auth_middleware` constant-time compare on dev router; `dev_endpoints_require_configured_bearer_token` test; existing dev endpoint tests pass.
- [x] Empty token fails config; docs/roadmap updated; checks pass - evidence: test `empty_token` Config error; docs; checks below.

## OpenSpec scenarios

### dadl-runtime-api

- [x] Optional dev endpoint bearer authentication / Dev endpoints require matching bearer token - evidence: security_api test requests `/api/dev/check` without/wrong/correct token and `/api/dev/templates` correct token.
- [x] Optional dev endpoint bearer authentication / Empty token rejected and no-token local mode preserved - evidence: empty token `Runtime::new` Config error; existing `dev_api.rs` unauthenticated tests pass.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (security_api 9 tests, dev_api tests)
- `pnpm --dir apps/website test`: 13 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-dev-endpoint-auth --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Model watcher/hot reload part of X-02 remains a follow-up; bearer auth for dev endpoints is implemented.

## Residual gaps

- Runtime model watcher/hot reload and remaining backlog items remain.
