## Why

X-02: `/api/dev/*` endpoints are unauthenticated local Studio endpoints; exposing them
beyond loopback needs an access boundary. Add optional bearer-token protection while
preserving zero-config localhost behavior when no dev token is configured.

## What Changes

- Add `SecurityOptions.dev_token: Option<String>` (reject empty string as config error)
  and runtime/cli `--dev-token` / `DADL_DEV_TOKEN` resolution for `dadl dev` and
  `dadl-runtime`.
- When dev endpoints are enabled and `dev_token` is set, `/api/dev/*` routes require
  `Authorization: Bearer <dev_token>` (constant-time comparison) and return structured
  `401 UNAUTHENTICATED` otherwise; disabled endpoints remain 404.
- Add security tests/docs/roadmap update.

## Capabilities

- `dadl-runtime-api` (added): optional bearer auth for local dev endpoints.

## Assumptions

- `dev_token` is a separate operational access token, not a model actor token; it is
  required only for `/api/dev/*` and does not affect `/api/entities`, `/health`,
  `/api/model`, `/metrics`.
- Empty `dev_token` fails runtime config validation (same pattern as token secret).
- No token configured keeps current unauthenticated local behavior (Studio dev flow).
- Model watcher/hot reload remains separate X-02 follow-up.
