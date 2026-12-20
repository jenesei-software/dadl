# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Runner** -> decision: Playwright `webServer` starts `node e2e/fixture-server.mjs` on 127.0.0.1:4173 after `pnpm build`; config uses `channel: process.env.PLAYWRIGHT_CHANNEL || "chrome"`; script `e2e` runs `pnpm build && playwright test`.
- **Fixture** -> decision: Node http static server serving `dist` with SPA fallback and mock endpoints `/health`, `/api/model`, `/api/auth/refresh`, `/api/auth/revoke`, `/api/entities/issue/query`, `/api/entities/issue`, `/api/entities/issue/issue-1`, `/api/entities/issue/issue-1/history` (json/csv). Valid bearer tokens `e2e-access-2`; refresh token `e2e-refresh` rotates; entity/history require valid non-revoked bearer.
- **Test** -> decision: Playwright spec `web-runtime.spec.ts` checks refresh login/storage, table computed display, card navigation, History region row, CSV download filename, sign-out calls revoke and clears inputs/localStorage.
- **Docs** -> decision: docs/web-runtime.md E2E section + commands; roadmap R-04/X-05 note browser E2E done.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Real backend E2E in CI | Integration drift | Fixture API tests browser/bundle; existing Rust/PG/frontend CI covers backend; optional real runtime E2E future | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
