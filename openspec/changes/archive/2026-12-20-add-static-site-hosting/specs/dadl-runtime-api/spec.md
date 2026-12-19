## MODIFIED Requirements

### Requirement: Static web runtime hosting

`dadl-runtime` SHALL accept an optional `--web-dir <dir>` path and serve the built web
runtime from that directory, while existing `/health`, `/api/model`, and entity API
routes retain precedence. For unknown non-API paths, hosting MUST serve
`<web-dir>/404.html` with `404 Not Found` when that file exists; otherwise it MUST fall
back to `index.html` (SPA behavior). Startup MUST fail with an error if the configured
directory does not exist. Library callers MUST be able to configure the same hosting on
a runtime router.

#### Scenario: Static assets and SPA fallback are served

- **WHEN** `--web-dir` points to a built app containing `index.html` and assets without `404.html`
- **THEN** root/assets requests return those files and unknown non-API paths return `index.html`

#### Scenario: Static not-found page is served with 404

- **WHEN** `--web-dir` contains `404.html` and a client requests an unknown non-API path
- **THEN** the response has status 404 and returns the `404.html` content

#### Scenario: API routes keep precedence

- **WHEN** static hosting is enabled and a client requests `/api/model` or `/health`
- **THEN** the API handler responds instead of static fallback

#### Scenario: Missing web directory fails startup

- **WHEN** `--web-dir` points to a nonexistent path
- **THEN** runtime startup returns an error before serving requests
