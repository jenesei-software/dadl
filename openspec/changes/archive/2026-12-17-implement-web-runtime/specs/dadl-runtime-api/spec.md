## ADDED Requirements

### Requirement: Static web runtime hosting

`dadl-runtime` SHALL accept an optional `--web-dir <dir>` path and serve the built web
runtime from that directory with SPA fallback to `index.html` for non-API paths, while
existing `/health`, `/api/model`, and entity API routes retain precedence. Startup MUST
fail with an error if the configured directory does not exist. Library callers MUST be
able to configure the same hosting on a runtime router.

#### Scenario: Static assets and SPA fallback are served

- **WHEN** `--web-dir` points to a built app containing `index.html` and assets
- **THEN** root/assets requests return those files and unknown non-API paths return `index.html`

#### Scenario: API routes keep precedence

- **WHEN** static hosting is enabled and a client requests `/api/model` or `/health`
- **THEN** the API handler responds instead of static fallback

#### Scenario: Missing web directory fails startup

- **WHEN** `--web-dir` points to a nonexistent path
- **THEN** runtime startup returns an error before serving requests
