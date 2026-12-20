# dadl-runtime-security Specification

## Purpose

Define production hardening for the DADL runtime HTTP API: signed bearer token
authentication, dev endpoint gating, CORS allowlists, and global rate limiting.

## Requirements

### Requirement: Signed bearer token authentication

When `security.token_secret` is set, entity endpoints MUST require
`Authorization: Bearer <token>` signed with HMAC-SHA256 (`dadl1.<payload>.<sig>`
carrying `sub` UUID and optional `exp`). Missing/malformed/tampered/unknown/expired
tokens return 401 `UNAUTHENTICATED`; `X-DADL-Actor` MUST NOT bypass it. `/health` and
`/api/model` stay open. `dadl token`/`issue_actor_token` issue tokens; without a
secret existing header behavior remains.

#### Scenario: Valid bearer token authorizes actor

- **WHEN** a client sends a valid signed token for an actor whose role is allowed on the entity/action
- **THEN** the entity request succeeds using the token subject actor and role

#### Scenario: Invalid or bypass token is rejected

- **WHEN** the token is missing, malformed, tampered, expired, or only `X-DADL-Actor` is supplied while token auth is enabled
- **THEN** the endpoint returns 401 `UNAUTHENTICATED` without mutating data

### Requirement: Dev endpoints disabled by default

Runtime `/api/dev/*` routes MUST be registered only when `security.dev_endpoints` is
enabled (`--dev-endpoints` or `RuntimeOptions.security`). When disabled, requests to
`/api/dev/*` MUST return 404 `NOT_FOUND`; `dadl dev` enables dev endpoints for local
Studio usage.

#### Scenario: Dev routes return 404 when disabled

- **WHEN** a runtime starts with default security options and a client calls `/api/dev/templates` or `/api/dev/check`
- **THEN** the response is 404 `NOT_FOUND`

#### Scenario: Dev routes work when enabled

- **WHEN** runtime/CLI enables dev endpoints and Studio calls `/api/dev/check`
- **THEN** check/graph/eval/templates endpoints respond normally

### Requirement: CORS allowlist and rate limiting middleware

Runtime SHALL apply CORS allowlist middleware when `security.cors_origins` is non-empty:
listed origins (or `*`) MUST receive `Access-Control-Allow-Origin` and preflight
OPTIONS MUST succeed; unlisted origins MUST NOT receive the header. Invalid origin
values MUST fail runtime startup. When `security.rate_limit_rps` is set, runtime MUST
enforce a global token-bucket limit (capacity=rps) and return 429 `RATE_LIMITED`
structured JSON when exceeded; unset disables limiting.

#### Scenario: CORS allows listed origins and rejects others

- **WHEN** requests with `Origin` from a configured origin, an unlisted origin, or preflight OPTIONS arrive
- **THEN** listed origin gets ACAO/preflight success, unlisted gets no ACAO, and invalid configured origins fail startup

#### Scenario: Rate limit returns structured 429

- **WHEN** a client exceeds configured requests per second
- **THEN** the excess request returns 429 with `{error:{code:"RATE_LIMITED",message}}`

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
