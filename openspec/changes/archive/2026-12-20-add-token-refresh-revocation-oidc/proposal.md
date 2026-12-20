## Why

R-01 (and remaining R-04 auth UX): bearer auth currently supports only stateless
HMAC access tokens with no refresh/revocation, no OIDC/JWKS verification, and the web
runtime has no refresh/sign-out flow.

## What Changes

- Extend HMAC tokens with `jti` and `typ` (`access`/`refresh`), add
  `issue_refresh_token` and claim-returning verifier; keep existing tokens compatible
  (missing `typ` treated as access).
- Add revocation sets: static `DADL_AUTH_REVOKED_TOKENS`/`revoked_tokens` and runtime
  in-memory revocation via `POST /api/auth/revoke` (stores raw token and `jti`).
- Add `POST /api/auth/refresh` accepting a refresh token and issuing rotated
  access+refresh token pair with configurable TTLs; refresh tokens are single-use.
- Add OIDC/JWKS RS256 verification from `--oidc-jwks-file` / `DADL_OIDC_JWKS_FILE`
  with optional issuer/audience checks; bearer auth accepts HMAC dadl1 tokens and/or
  OIDC JWTs.
- Add web runtime refresh token/sign-out controls and login credential UI updates;
  tests/docs/roadmap.

## Capabilities

- `dadl-runtime-security` (modified): token refresh, revocation, OIDC/JWKS verification.
- `dadl-web-runtime` (modified): refresh/sign-out credential UX.

## Assumptions

- Revocation is in-memory plus configurable static denylist; durable external
  revocation store remains deployer responsibility.
- OIDC JWKS is loaded from a local JSON file (fetch/caching from remote IdP discovery
  is left to deployment tooling); RS256 tokens require exp and sub UUID, with optional
  iss/aud/nbf validation.
- Refresh tokens rotate on use; token TTL defaults are 3600s access / 86400s refresh.
