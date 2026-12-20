## ADDED Requirements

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
