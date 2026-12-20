## Why

R-01/R-04 follow-up: runtime verifies OIDC JWTs and supports discovery/JWKS caching, but
the web runtime has no hosted-IdP authorization-code login redirect; users must paste
tokens manually.

## What Changes

- Extend OIDC security config with `--oidc-client-id`, `--oidc-client-secret`,
  `--oidc-redirect-uri`, `--oidc-scopes`, `--oidc-authorization-endpoint`, and
  `--oidc-token-endpoint` (env `DADL_OIDC_*`), resolving missing endpoints from cached
  discovery; startup validates login config (client id, redirect uri, endpoints/JWKS
  source).
- Add runtime endpoints `GET /api/auth/oidc/config` (public login config or
  `{enabled:false}`) and `POST /api/auth/oidc/exchange` (server-side authorization-code
  + PKCE token exchange with optional client secret via HTTP POST form; returns tokens
  or 502 structured `OIDC_EXCHANGE_FAILED`).
- Add web runtime OIDC sign-in: fetch config, generate state/PKCE S256 verifier in
  sessionStorage, redirect to authorization endpoint, handle callback code/state/error,
  exchange code, store tokens, clean URL, surface errors; tests/docs/roadmap.

## Capabilities

- `dadl-runtime-security` (modified): OIDC login config/exchange endpoints.
- `dadl-web-runtime` (modified): OIDC sign-in redirect flow.

## Assumptions

- Browser is a public PKCE client; client secret (if configured) stays server-side and
  is used only by the runtime exchange endpoint.
- Access tokens returned by the IdP are verified by normal runtime OIDC/JWKS bearer
  checks; no id_token validation is performed here.
