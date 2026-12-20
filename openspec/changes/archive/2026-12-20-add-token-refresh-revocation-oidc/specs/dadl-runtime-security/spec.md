## ADDED Requirements

### Requirement: Token refresh and revocation

HMAC bearer tokens SHALL carry `jti` and `typ` (`access`/`refresh`). Refresh tokens
SHALL be issued with `issue_refresh_token`/CLI `--refresh`, exchanged at
`POST /api/auth/refresh` for a rotated access+refresh pair, and be single-use.
`POST /api/auth/revoke` SHALL revoke the presented valid access token; configured
`revoked_tokens`/`DADL_AUTH_REVOKED_TOKENS` SHALL reject matching token or `jti`.
Revoked/refresh/expired/invalid tokens MUST return 401 `UNAUTHENTICATED`.

#### Scenario: Refresh rotates tokens and rejects reuse

- **WHEN** a client refreshes with a valid refresh token and then reuses it
- **THEN** the first call returns a new access/refresh pair with configured TTL, and the reused old token returns 401

#### Scenario: Revocation blocks access

- **WHEN** a valid access token is revoked via `/api/auth/revoke` or matches the configured denylist
- **THEN** subsequent entity requests with that token return 401 while other tokens remain valid

### Requirement: OIDC/JWKS RS256 bearer verification

When `oidc_jwks_file` is configured (CLI `--oidc-jwks-file`, env
`DADL_OIDC_JWKS_FILE`), runtime SHALL accept RS256 JWTs signed by a matching RSA JWK
(`kid`), validating signature, `exp`, optional `nbf`, and configured issuer/audience,
with `sub` as actor UUID. Invalid/unknown-key/expired/wrong-issuer/audience tokens
MUST return 401. Startup MUST reject unreadable/malformed JWKS configuration.

#### Scenario: Valid OIDC token authorizes and invalid token is rejected

- **WHEN** a client sends a valid RS256 JWT matching configured JWKS/issuer/audience versus an invalid signature, expired token, or wrong issuer/audience
- **THEN** the valid token authorizes entity requests and invalid cases return 401 UNAUTHENTICATED
