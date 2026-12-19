## ADDED Requirements

### Requirement: Optional dev endpoint bearer authentication

When `/api/dev/*` endpoints are enabled and `SecurityOptions.dev_token` /
`--dev-token` / `DADL_DEV_TOKEN` is configured, the runtime SHALL require
`Authorization: Bearer <token>` on `/api/dev/*` (constant-time compare) and return
`401 UNAUTHENTICATED` otherwise. Empty dev token MUST fail config validation. With no
dev token configured, dev endpoints keep local unauthenticated behavior; disabled dev
endpoints still return 404.

#### Scenario: Dev endpoints require matching bearer token

- **WHEN** `dev_endpoints` and `dev_token` are enabled and `/api/dev/check` or
  `/api/dev/templates` is called without/wrong bearer versus correct bearer
- **THEN** missing/wrong token returns 401 `UNAUTHENTICATED` and correct token returns normal 200 dev response

#### Scenario: Empty token rejected and no-token local mode preserved

- **WHEN** runtime is configured with an empty dev token, or dev endpoints with no token
- **THEN** empty token fails startup configuration; no-token dev endpoints remain accessible locally
