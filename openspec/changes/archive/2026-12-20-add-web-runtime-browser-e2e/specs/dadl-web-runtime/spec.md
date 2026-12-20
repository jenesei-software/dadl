## ADDED Requirements

### Requirement: Browser E2E coverage

The web runtime SHALL include a Playwright E2E suite runnable with
`pnpm --dir apps/web-runtime e2e` against the built SPA using a deterministic fixture
API. The suite MUST exercise refresh-token login, entity table/card display, workflow
history panel, authenticated CSV download, and sign-out clearing stored credentials.

#### Scenario: E2E auth, history export, and sign-out flow

- **WHEN** the Playwright suite starts the built app and the user refreshes with a valid refresh token, opens a record card, views history, exports CSV, and signs out
- **THEN** the table/card/history render, CSV downloads with the expected filename, localStorage tokens are populated then cleared, and requests carry the refreshed bearer token
