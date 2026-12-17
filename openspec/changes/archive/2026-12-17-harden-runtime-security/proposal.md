## Goal

Harden the runtime HTTP surface for production: signed bearer-token
authentication, disabled-by-default dev endpoints, CORS allowlist middleware, and
configurable rate limiting, with CLI/runtime configuration, token issuing tool, tests,
and docs.

## Context

The runtime currently trusts `X-DADL-Actor` for permissions and exposes unauthenticated
`/api/dev/*` endpoints whenever `/api/dev` routes are registered; there is no CORS or
rate limiting. Production deployments need a signed token mechanism, safer dev-endpoint
defaults, CORS controls, and basic abuse protection. This change adds those controls
without breaking local `dadl dev`/Studio flows.

## In scope / out of scope

### In scope

- `SecurityOptions` on `RuntimeOptions` (`token_secret: Option<String>`,
  `dev_endpoints: bool` default false, `cors_origins: Vec<String>`,
  `rate_limit_rps: Option<u32>`).
- HS256-style compact bearer tokens (`dadl1.<base64url(payload)>.<base64url(hmac)>`)
  with payload `sub` actor UUID and optional `exp`; public
  `issue_actor_token(secret, actor_id, ttl_seconds)` helper; `dadl token --actor
  <uuid> --secret <secret|env DADL_AUTH_SECRET> [--ttl-seconds]` CLI command.
- Runtime auth: when token secret configured, entity endpoints require valid
  `Authorization: Bearer <token>`; token subject resolves actor/role through storage
  and permissions; invalid/missing/expired tokens return 401 `UNAUTHENTICATED`;
  `X-DADL-Actor` cannot bypass token auth. Health/model stay open.
- Dev endpoint gating: `/api/dev/*` registered only when `dev_endpoints` enabled
  (CLI `--dev-endpoints`, `dadl dev` enables automatically, tests opt in); otherwise
  return 404 `NOT_FOUND`.
- CORS middleware using tower-http `cors`: allow configured origins (or `*`) for API
  methods/headers; preflight handled; invalid origins rejected at runtime startup.
- Global token-bucket rate limiter middleware: `rate_limit_rps` config; capacity=rps;
  over-limit responses 429 `RATE_LIMITED` JSON; disabled when unset.
- CLI `dadl-runtime` flags/env: `--token-secret`/`DADL_AUTH_SECRET`,
  `--dev-endpoints`, `--cors-origin` repeated or `DADL_CORS_ORIGINS` comma list,
  `--rate-limit-rps`.
- Tests: runtime security integration tests (token success/failure/tamper/expiry,
  header bypass rejection, dev endpoint 404 when disabled, CORS headers/preflight,
  rate limit 429), CLI token command test, existing dev API tests updated to enable
  dev endpoints, `dadl dev` runtime options enable dev endpoints.
- Docs: `docs/runtime.md` security/auth/dev flags/CORS/rate limit/429 error and binary
  flags, `docs/devtools.md` `dadl token`, `docs/studio.md` `--dev-endpoints` manual
  studio command, `README.md` production notes, `docs/data-engine.md` status.

### Out of scope

- Full JWT library interop/JWKS/OIDC identity provider, refresh/revocation lists,
  user login UI, RBAC changes beyond existing permissions.
- Per-IP/Redis rate limiting (single-process in-memory token bucket), HTTPS/TLS
  termination at runtime, WAF/security headers.
- PostgreSQL pooling/TLS/OpenAPI (separate follow-ups).

## Acceptance criteria

- [ ] Token auth works end-to-end via library/CLI token issuing and runtime
  `Authorization: Bearer` verification; old header auth unchanged when no secret set.
- [ ] Dev endpoints are disabled by default and enabled via config/CLI/`dadl dev`.
- [ ] CORS allowlist/preflight and rate limiter behave as configured with structured
  errors and startup validation.
- [ ] Existing tests/frontends remain green; new security tests, docs, and SDD checks
  pass.

## Capabilities

### New Capabilities

- `dadl-runtime-security`: bearer token authentication, dev endpoint gating, CORS, and
  rate limiting for the runtime HTTP API.

### Modified Capabilities

- `dadl-permissions`: runtime actor authentication accepts bearer tokens when
  configured, otherwise existing actor header behavior.

## Assumptions

- Token format is a compact custom HS256-like format using HMAC-SHA256 implemented
  with existing `sha2` dependency; secret is a shared string from flag/env/config.
- Token expiry check rejects tokens with `exp <= now` Unix seconds; TTL `0` in helper/
  CLI issues an immediately expired token (useful for tests) and default CLI TTL is
  3600 seconds.
- Rate limiter is global per runtime instance (not per-IP), capacity equals configured
  rps, refill rate rps; suitable for basic protection.
- CORS origin strings are exact `HeaderValue`s; `*` enables any origin; credentials are
  not enabled.
- Existing `RuntimeOptions` literals updated with security defaults; `dev_api` tests
  and `dadl dev` enable dev endpoints explicitly.
