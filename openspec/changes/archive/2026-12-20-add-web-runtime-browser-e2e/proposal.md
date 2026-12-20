## Why

R-04/X-05 residual: component tests cover the web runtime with a fake fetch, but there
is no real-browser E2E automation exercising the built bundle, auth credential flow,
card history/CSV export, and sign-out.

## What Changes

- Add `@playwright/test` devDependency and `e2e` script to `apps/web-runtime`.
- Add a deterministic Node fixture server serving the built `dist/` SPA and mock
  model/auth/entity/history endpoints (bearer auth validation, refresh rotation,
  revocation, CSV history export).
- Add Playwright spec covering load, refresh-token login (localStorage + bearer
  header), table/card navigation, history panel, CSV download, and sign out.
- Document E2E command/requirements (`PLAYWRIGHT_CHANNEL`, system Chrome) and update
  roadmap R-04/X-05.

## Capabilities

- `dadl-web-runtime` (modified): real-browser E2E coverage for token/login/history UX.

## Assumptions

- Playwright uses the system Chrome channel (`channel: "chrome"`, overridable via
  `PLAYWRIGHT_CHANNEL`) to avoid downloading browser binaries in CI/local; fixture
  server is deterministic and does not require PostgreSQL/Docker.
- `pnpm --dir apps/web-runtime e2e` builds first then runs the suite.
