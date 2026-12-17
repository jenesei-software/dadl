# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-runtime/**, crates/dadl-cli/**, docs/runtime.md, docs/devtools.md, docs/studio.md, docs/data-engine.md, README.md

Planning fingerprint: `sha256:996480cd6d5ff2c219a6b018a018956054500cd100f23961d62458c045fabff1`

Implementation fingerprint: `sha256:9a4f6e88540c6084740ceb162c5a6d4015490e5647a9becf9819e6cfa5f549c9`

## Acceptance criteria

- [x] Token auth works end-to-end via library/CLI token issuing and runtime `Authorization: Bearer` verification; old header auth unchanged when no secret set - evidence: `issue_actor_token`/`verify_actor_token` unit tests; `security_api.rs` verifies valid token 200, wrong secret/tampered/expired/malformed/missing/X-DADL-Actor-only 401, open model requires token when secret set; `dadl token` CLI test issues parseable token and errors; existing header auth tests pass with default options.
- [x] Dev endpoints are disabled by default and enabled via config/CLI/`dadl dev` - evidence: `dev_endpoints_disabled_by_default` asserts 404 NOT_FOUND for `/api/dev/templates`/check; `dev_api.rs` enables `SecurityOptions.dev_endpoints` and passes; `dadl dev` sets dev_endpoints true; CLI docs/flag `--dev-endpoints`.
- [x] CORS allowlist/preflight and rate limiter behave as configured with structured errors and startup validation - evidence: `cors_allowlist_and_preflight` asserts allowed origin ACAO, unlisted no ACAO, OPTIONS preflight success/methods header, invalid origin `RuntimeError::Config`; `rate_limit_returns_structured_429` asserts first 200 then 429 `RATE_LIMITED` JSON.
- [x] Existing tests/frontends remain green; new security tests, docs, and SDD checks pass - evidence: workspace 146 Rust tests passed, web-runtime 7 + Studio 4 tests passed, fmt/clippy/OpenSpec/sdd-state pass; docs/runtime security section/flags/429, docs/devtools `dadl token`, docs/studio `--dev-endpoints`, README production flags, data-engine status updated.

## OpenSpec scenarios

### dadl-runtime-security

- [x] Signed bearer token authentication / Valid bearer token authorizes actor - evidence: `bearer_token_auth_success_and_rejections` sends `Authorization: Bearer <token>` for seeded admin actor and receives 200 list.
- [x] Signed bearer token authentication / Invalid or bypass token is rejected - evidence: same test rejects missing header, `X-DADL-Actor` only, wrong secret, tampered token, expired TTL=0 token, non-Bearer authorization; unauthorized POST returns 401 without mutation.
- [x] Dev endpoints disabled by default / Dev routes return 404 when disabled - evidence: `dev_endpoints_disabled_by_default` tests GET templates and POST check return 404 `NOT_FOUND`.
- [x] Dev endpoints disabled by default / Dev routes work when enabled - evidence: `dev_api.rs` runs with `dev_endpoints: true` and all check/graph/eval/templates tests pass; `dadl dev` enables dev endpoints.
- [x] CORS allowlist and rate limiting middleware / CORS allows listed origins and rejects others - evidence: security test verifies allowed origin header/preflight and no header for evil origin; invalid origin startup returns Config error.
- [x] CORS allowlist and rate limiting middleware / Rate limit returns structured 429 - evidence: security test sends two immediate `/api/model` requests with `rate_limit_rps: Some(1)`, second returns 429 `RATE_LIMITED`.

### dadl-permissions

- [x] Runtime actor authentication and authorization / Allowed role action succeeds - evidence: bearer-token actor resolves admin role and entity list succeeds; existing header-auth permission tests pass.
- [x] Runtime actor authentication and authorization / Missing or unknown actor rejected - evidence: token missing/invalid/expired/unknown actor returns 401; legacy missing/bad/unknown X-DADL-Actor tests pass.
- [x] Runtime actor authentication and authorization / Forbidden role action rejected - evidence: existing permission tests (member delete/role-create 403, missing policy 403) remain green.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 146 tests total (including 5 security API tests, token unit tests, CLI token test)
- `cargo test -p dadl-runtime --test security_api`: 5 passed
- `cargo test -p dadl-cli --test devtools_cli`: 5 passed
- `cargo run -p dadl-runtime -- --help`: lists `--token-secret`, `--dev-endpoints`, `--cors-origin`, `--rate-limit-rps`
- `pnpm --dir apps/web-runtime test`: 7 passed; `pnpm --dir apps/studio test`: 4 passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. Token format is a custom compact HMAC-SHA256 bearer token rather than full JWT/OIDC interop as scoped in `clarify.md`.

## Residual gaps

- None for this change. OIDC/JWKS/revocation/login UI, per-IP/distributed rate limiting, runtime TLS termination, PostgreSQL pooling/TLS, and OpenAPI remain follow-ups.
