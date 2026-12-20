# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Config** -> decision: SecurityOptions add oidc_client_id/client_secret/redirect_uri/scopes/authorization_endpoint/token_endpoint; CLI flags/env DADL_OIDC_*. validate_oidc_config requires client_id/redirect_uri and (explicit auth+token endpoints or discovery_url) plus existing JWKS source when login configured; validate URLs; scopes default "openid profile email". Discovery cached in OidcState with TTL; resolve endpoints/issuer from discovery when explicit missing.
- **Endpoints** -> decision: GET /api/auth/oidc/config -> login_config (None -> {enabled:false}); POST /api/auth/oidc/exchange body required strings code/code_verifier/redirect_uri (nonempty, redirect_uri matches configured) -> exchange_code POST application/x-www-form-urlencoded grant_type=authorization_code/code/redirect_uri/client_id/code_verifier (+client_secret optional) via TcpStream/native-tls existing HTTP helper; parse JSON response require access_token string; return access_token/refresh_token/token_type/expires_in/id_token if present; errors 400 INVALID_BODY or 502 OIDC_CONFIG_ERROR/OIDC_EXCHANGE_FAILED.
- **Web runtime** -> decision: OidcApi config/exchange via DadlApi; `src/oidc.ts` helpers random state/verifier (crypto.getRandomValues + base64url), SHA-256 challenge via crypto.subtle (fallback error if unavailable), buildAuthorizeUrl, callback state/verifier sessionStorage key `dadl.oidc.session`, consume/clear. App on load fetch config (ignore failures -> disabled), effect on mount handles `code`/`state`/`error` query params once, exchange, store tokens, remove params via history.replaceState; Sign in with OIDC button when enabled redirects; callback errors in credentialError. Tests use fake api/crypto? jsdom has crypto.subtle maybe Node webcrypto; mock via vi.stubGlobal if needed.
- **Tests/docs** -> decision: security_api test with mock HTTP server implementing discovery/token endpoints and config/exchange; web runtime App tests for button redirect params + callback token exchange/storage/cleanup + error/state mismatch; docs runtime/web-runtime/roadmap update R-01/R-04 hosted IdP done (live-backend E2E optional remains).

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Live-backend browser E2E with real IdP | Integration timing | Fixture/unit coverage; live backend E2E remains optional deployment check | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
