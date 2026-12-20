## ADDED Requirements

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
