# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/src/{security.rs,oidc.rs,main.rs,api.rs}, crates/dadl-runtime/tests/security_api.rs, apps/web-runtime/src/{model.ts,api.ts,oidc.ts,App.tsx,App.test.tsx}, docs/{runtime.md,web-runtime.md,roadmap.md}

Planning fingerprint: `sha256:a15e47a1bee2f951aa785d822b96250c255115b30bceff970a49af35fe5b7281`

Implementation fingerprint: `sha256:d95feaa132cdd2c163ab108bc7049d8032eac1f60d658ea31300bea508dc738c`

## Acceptance criteria

- [x] OIDC login options/CLI flags/env, startup validation (client id, redirect URI, explicit endpoints or discovery, JWKS source), cached discovery endpoint resolution - evidence: code and `oidc_login_config_and_code_exchange` test asserts invalid missing-redirect/missing-token-endpoint configs fail with `RuntimeError::Config`.
- [x] `GET /api/auth/oidc/config` public config + `POST /api/auth/oidc/exchange` server-side form POST token exchange - evidence: mock IdP test passes: config returns enabled fields without secret/token endpoint, exchange sends form with code/verifier/client_id/client_secret/redirect_uri and returns access/refresh/token_type, bad code returns 502 OIDC_EXCHANGE_FAILED with invalid_grant, redirect mismatch 502, missing fields 400 INVALID_BODY, default runtime config enabled false.
- [x] Web runtime Sign in with OIDC PKCE/state redirect, callback exchange/storage/URL cleanup, error/state mismatch handling - evidence: 3 App tests pass (PKCE redirect params + sessionStorage state/verifier, callback exchange body + localStorage tokens + query cleanup preserving `keep=1` + data render, state mismatch and error callback banners without tokens/exchange).
- [x] Docs updated (`docs/runtime.md`, `docs/web-runtime.md`, `docs/roadmap.md`) - evidence: flags/endpoints/flow/limitations and R-01/R-04 status documented.

## OpenSpec scenarios

### dadl-runtime-security

- [x] OIDC login config endpoint / OIDC login config exposes public fields - evidence: mock-IdP test config assertions and disabled config assertion.
- [x] OIDC authorization-code exchange endpoint / OIDC code exchange and failures - evidence: mock-IdP exchange success/error/mismatch/missing assertions passing.

### dadl-web-runtime

- [x] Hosted OIDC sign-in redirect flow / OIDC sign-in redirects and completes callback - evidence: redirect and callback tests passing with PKCE/state/localStorage/URL cleanup.
- [x] Hosted OIDC sign-in redirect flow / OIDC callback errors are surfaced safely - evidence: state mismatch and error callback tests assert banner, no token storage, session cleared, no exchange call.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (including security_api `oidc_login_config_and_code_exchange`)
- `pnpm --dir apps/web-runtime test` / `build`: 13 passed / passed; `pnpm --dir apps/web-runtime e2e`: 1 passed
- `pnpm --dir apps/studio test` / `build`: 6 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed; `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- Token exchange is performed server-side by the runtime rather than directly from the browser; the browser remains a PKCE public client and never sees `oidc_client_secret`.
- No id_token validation is performed; returned access tokens are verified on API requests via configured OIDC/JWKS bearer verification.

## Residual gaps

- Live-backend/live-IdP browser E2E remains an optional deployment check; automated coverage uses mock IdP HTTP server and component tests.
