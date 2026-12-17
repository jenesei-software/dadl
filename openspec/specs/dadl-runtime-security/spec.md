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
