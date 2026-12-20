# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Token format** -> decision: keep `dadl1.<payload>.<sig>`; payload adds `jti` (UUID) and `typ` (`access`/`refresh`); verify_token defaults missing `typ` to `access`; refresh endpoint requires `typ=refresh`; access verifier rejects refresh tokens.
- **Revocation** -> decision: `SecurityOptions.revoked_tokens: Vec<String>` (CLI repeatable env comma list); runtime in-memory revoked set (std Mutex<BTreeSet<String>>) stores raw token and jti; endpoints `POST /api/auth/revoke` (requires valid access Bearer, returns 204) and `POST /api/auth/refresh` (body `{refresh_token}`, returns `{token_type,access_token,refresh_token,expires_in,actor_id}`, rotates by revoking old refresh). Both return 401 for invalid/revoked tokens; refresh without secret returns 501.
- **TTL config** -> decision: SecurityOptions `token_ttl_seconds`, `refresh_ttl_seconds` default 0 meaning fallback 3600/86400; CLI flags/env `DADL_TOKEN_TTL_SECONDS`/`DADL_REFRESH_TTL_SECONDS` defaults 3600/86400; CLI `token --refresh` issues refresh token.
- **OIDC** -> decision: `oidc.rs` verifies JWT RS256 using JWKS file JSON and pure-Rust big-int RSA PKCS#1 v1.5 SHA-256; claims exp required, nbf optional, iss/aud optional configured checks, sub UUID; kid selects key else try keys; startup validates file JSON/keys; bearer selection uses HMAC if `dadl1` + secret else OIDC if configured; auth active if secret or jwks configured.
- **Web UI** -> decision: add Refresh token input + Refresh + Sign out in topbar; Refresh calls new DadlApi.refresh(refreshToken), applies returned tokens/localStorage; Sign out calls DadlApi.revoke(), clears token/actor state/localStorage; API methods include auth headers as appropriate; tests cover refresh and sign out.
- **Tests/docs** -> decision: token unit tests; security_api tests refresh reuse/revoke/static revoked; OIDC test with generated RSA JWK vector; web tests; docs runtime/web-runtime/roadmap R-01/R-04.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Remote JWKS fetch/caching/discovery | Dynamic IdP keys | Local JWKS file supported; deployer refreshes file/restarts or future fetch | architect |
| Durable revocation store | Restart revocation | Static env denylist + in-memory runtime set; external store future | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
