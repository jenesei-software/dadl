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

### Requirement: Remote OIDC discovery and cached JWKS

Runtime SHALL support `oidc_discovery_url` (fetch `.well-known/openid-configuration`
and use its `jwks_uri`, validating discovery issuer when configured) and
`oidc_jwks_url` (direct JWKS), in addition to `oidc_jwks_file`. Remote JWKS fetches
MUST be cached for `oidc_jwks_cache_seconds` (default 300; 0 disables), and a
verification failure MUST trigger one forced refresh retry for URL sources. Invalid
URL config MUST fail startup; fetch/parse errors MUST reject auth without panics.

#### Scenario: Discovery and JWKS fetch are cached

- **WHEN** runtime is configured with a local HTTP discovery URL and a valid OIDC token is sent twice within cache TTL
- **THEN** the first request fetches discovery+JWKS and authorizes, and the second request authorizes using cached JWKS without extra fetches

#### Scenario: Key rotation refresh and bad config

- **WHEN** token verification fails against cached URL JWKS or OIDC URL config is malformed
- **THEN** runtime retries one forced JWKS refresh before returning 401, and malformed URL config fails startup with a configuration error

### Requirement: Durable storage-backed token revocation

`StoragePort` SHALL expose default `is_token_revoked`/`revoke_token` methods
(hash + jti keys); memory and PostgreSQL adapters MUST persist revocations
transactionally (PostgreSQL `_dadl.revoked_tokens`). Runtime auth MUST reject tokens
revoked in any of static config, local set, or storage; `/api/auth/revoke` and refresh
rotation MUST persist revocations through storage so later runtime instances/restarts
reject the token. Adapters without durable support remain backward compatible.

#### Scenario: Revocation survives runtime restart and Postgres reconnect

- **WHEN** an access token is revoked through the runtime and a new runtime/storage session starts against the same backing storage
- **THEN** the revoked token returns 401 for hash and jti matches while other tokens still work

### Requirement: Query, entity, and pool metrics

`GET /metrics` SHALL include `dadl_entity_operations_total{operation,result}` counters
for create/read/update/delete/list/query outcomes,
`dadl_storage_pool_connections{state="available|in_use|max"}`, and
`dadl_storage_pool_waiting_requests` gauges sourced from `StoragePort::pool_stats()`
(zeros when unavailable), without breaking existing metric names/formats.

#### Scenario: CRUD and pool metrics are reported

- **WHEN** record create/read/list/query operations run and `/metrics` is scraped
- **THEN** labeled operation counters reflect successful/error outcomes and pool gauge lines are present (memory adapter zeros, PostgreSQL adapter pool status)

### Requirement: Optional HTTP TLS termination

Runtime SHALL support `tls_cert_pem` and `tls_key_pem` (CLI `--tls-cert`/
`--tls-key`, env `DADL_TLS_CERT`/`DADL_TLS_KEY`): both must be configured together and
parse as native-tls PKCS#8 identity at startup, otherwise startup fails with config
error. `serve` MUST accept TLS connections on the bound listener using tokio-native-tls
and keep serving if a handshake fails.

#### Scenario: HTTPS runtime serves requests and rejects bad config

- **WHEN** runtime starts with valid cert/key PEM and serves HTTP API over TLS, or starts with only one/invalid PEM
- **THEN** HTTPS requests succeed through TLS listener and bad/missing pair fails startup before serving

### Requirement: Shared storage-backed rate limiter

Runtime SHALL support `rate_limit_shared` (CLI `--rate-limit-shared`, env
`DADL_RATE_LIMIT_SHARED`) requiring positive `rate_limit_rps` and PostgreSQL adapter
provider; when enabled middleware MUST use `StoragePort::take_rate_limit` token bucket
per key via storage lease (shared across runtime instances/app schema), return 429
`RATE_LIMITED` on denial, and fall back to local limiter only when adapter returns
None.

#### Scenario: Two runtime instances share rate limit

- **WHEN** two runtimes share the same PostgreSQL app schema with shared rate limiting rps=1 and a request succeeds on the first
- **THEN** an immediate request on the second returns 429 RATE_LIMITED, and after refill succeeds again

### Requirement: OIDC login config endpoint

Runtime SHALL support OIDC login settings (`oidc_client_id`, `oidc_redirect_uri`,
optional secret/scopes, explicit or discovery-resolved authorization/token endpoints)
with startup validation. `GET /api/auth/oidc/config` SHALL return public
`{enabled, issuer, authorization_endpoint, client_id, redirect_uri, scopes,
response_type, code_challenge_method}` or `{enabled:false}` without secrets.

#### Scenario: OIDC login config exposes public fields

- **WHEN** a runtime configured with OIDC client login settings receives `GET /api/auth/oidc/config`
- **THEN** it returns enabled public login fields resolved from explicit/discovery endpoints without leaking client secret or token endpoint; unconfigured runtimes return `enabled:false`

### Requirement: OIDC authorization-code exchange endpoint

`POST /api/auth/oidc/exchange` SHALL accept `{code, code_verifier, redirect_uri}` and
perform a server-side form POST token exchange (PKCE verifier, optional client
secret, matching redirect URI), returning `access_token` and optional refresh/id
token fields, or structured `400 INVALID_BODY` / `502 OIDC_EXCHANGE_FAILED` errors.

#### Scenario: OIDC code exchange and failures

- **WHEN** clients post a valid exchange request versus a rejected code, mismatched redirect URI, or missing fields
- **THEN** valid exchange sends expected form parameters with secret server-side and returns tokens, while invalid requests/exchange failures return structured 400/502 errors

### Requirement: Policy decision metrics

`GET /metrics` SHALL include
`dadl_policy_decisions_total{entity,action,result}` counters tracking permission
authorization outcomes (`allowed`/`denied`) per entity/action when the active model
declares permissions, rendered deterministically alongside existing metrics.

#### Scenario: Policy decisions increment allowed and denied counters

- **WHEN** a permissions-enabled runtime handles an allowed entity request and a denied/missing-actor request and `/metrics` is scraped
- **THEN** labeled `allowed` and `denied` policy decision counters for the entity/action reflect those outcomes without breaking existing metrics

### Requirement: Runtime identity and permission hint endpoint

Runtime SHALL expose `GET /api/auth/me` returning `{authenticated, actor_id, role,
permissions_enabled, actions}`. For authenticated permissions-enabled actors, actions
SHALL map each declared entity policy action (`create`/`read`/`update`/`delete`) to
static hints `{allowed, fields}` based on role membership; missing/invalid actor
credentials MUST return `authenticated:false` with empty/denied hints and HTTP 200,
while models without permissions return `permissions_enabled:false`.

#### Scenario: Identity reports role-based action hints

- **WHEN** admin and member actors (or an unauthenticated request) call `GET /api/auth/me` on a permissions-enabled runtime
- **THEN** authenticated calls return actor id/role and per-entity action allowed/fields hints reflecting policy roles, and unauthenticated calls return authenticated false without error
