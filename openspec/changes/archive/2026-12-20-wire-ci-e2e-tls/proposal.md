## Why

D-04 and X-05 note optional CI wiring: TLS PostgreSQL verify-full test and web
runtime browser E2E suite exist but GitHub Actions does not run them yet.

## What Changes

- Extend `.github/workflows/ci.yml` rust job to start `compose.tls.yaml` via
  `scripts/postgres-tls.sh up`, run the env-gated `postgres_pool_tls` verify-full test
  against localhost:55433 with `.postgres-tls-certs/ca.crt`, and always tear down via
  `postgres-tls.sh down`.
- Extend web job to install Playwright chromium (`--with-deps`) and run
  `pnpm --dir apps/web-runtime e2e` with `PLAYWRIGHT_CHANNEL=chromium`.
- Update docs/roadmap notes and verify local e2e/TLS where environment allows.

## Capabilities

- `dadl-data-postgres-adapter` (modified): TLS harness exercised in CI.
- `dadl-web-runtime` (modified): browser E2E exercised in CI.

## Assumptions

- GitHub Ubuntu runners provide Docker/Compose and openssl for the TLS harness; the
  script's existing cygpath branch stays Windows-only and Linux path mounting works.
- Playwright browser download via `playwright install --with-deps chromium` is
  available in CI; local runs may use system Chrome as documented.
