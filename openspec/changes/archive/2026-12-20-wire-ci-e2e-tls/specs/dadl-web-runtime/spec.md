## ADDED Requirements

### Requirement: CI browser E2E coverage

Repository CI web job MUST install Playwright Chromium and run
`pnpm --dir apps/web-runtime e2e` with `PLAYWRIGHT_CHANNEL=chromium` after building
the SPA, exercising refresh login/history/CSV/sign-out against the fixture API.

#### Scenario: CI executes browser E2E suite

- **WHEN** the web CI job runs on GitHub Actions
- **THEN** it installs Chromium, runs the Playwright suite successfully, and fails the job on E2E failures
