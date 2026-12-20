# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/src/{token,oidc,access,api,runtime,security,main,lib}.rs, crates/dadl-runtime/tests/security_api.rs, crates/dadl-cli/src/main.rs, apps/web-runtime/src/{api.ts,model.ts,App.tsx,App.test.tsx}, docs/{runtime,web-runtime,roadmap}.md

Planning fingerprint: `sha256:c8b0f7529b177d47c4cfb22c559a4c68900ce96ef25f8dd289ed432f583ad6f5`

Implementation fingerprint: `sha256:a9a91948d17650b2435ee831810be122ba6174e6a5288ed610f31ef459e7186d`

## Acceptance criteria

- [x] HMAC tokens carry jti/typ; refresh tokens single-use rotated through `/api/auth/refresh` with configured TTLs - evidence: token unit tests, `refresh_rotation_and_revocation` asserts 200 response TTL 120/new tokens, reuse 401, access token exchange 401.
- [x] Revocation via `/api/auth/revoke` and static revoked_tokens rejects matching raw token/jti - evidence: same test revoke 204 -> entity 401 revoked; `static_denylist_rejects_matching_token_and_refresh_requires_secret` denylist 401 and unset refresh secret 501.
- [x] OIDC/JWKS RS256 verification validates signature/exp/nbf/issuer/audience/sub and startup rejects malformed JWKS - evidence: oidc unit test with fixed RSA JWK/JWT vectors; `oidc_jwks_rs256_authorizes_and_rejects` valid 200, expired/tampered/HMAC 401, wrong issuer/audience 401, invalid JWKS startup Config error.
- [x] Web runtime Refresh/Sign out UX with error banner and credential persistence/clearing - evidence: `refreshes tokens, surfaces refresh errors, and signs out` Vitest passes (10 tests total).

## OpenSpec scenarios

### dadl-runtime-security

- [x] Token refresh and revocation / Refresh rotates tokens and rejects reuse - evidence: `refresh_rotation_and_revocation`.
- [x] Token refresh and revocation / Revocation blocks access - evidence: revoke endpoint + static denylist tests.
- [x] OIDC/JWKS RS256 bearer verification / Valid OIDC token authorizes and invalid token is rejected - evidence: oidc unit + security integration tests.

### dadl-web-runtime

- [x] Web runtime refresh and sign-out / Refresh exchanges and stores rotated tokens - evidence: Vitest refresh test asserts localStorage token/refresh and query Authorization Bearer admin-token-2.
- [x] Web runtime refresh and sign-out / Sign out revokes and clears credentials - evidence: Vitest asserts `/api/auth/revoke` call with bearer token and cleared inputs/storage.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test`: 10 passed; build passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-token-refresh-revocation-oidc --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after archive

## Specification deviations

- None. Revocation is in-memory plus static configured denylist; OIDC JWKS is loaded from a configured local JSON file rather than fetched remotely.

## Residual gaps

- Remote OIDC discovery/JWKS fetch/caching and durable multi-replica revocation remain deployment follow-ups; hosted IdP login redirect is not part of web runtime.
