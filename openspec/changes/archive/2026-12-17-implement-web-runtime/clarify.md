# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Frontend stack** -> decision: React 19 + TypeScript + Vite + Vitest/Testing Library; frontend app under `apps/web-runtime`; pnpm workspace (`pnpm-workspace.yaml` + minimal root manifest scripts) is the application package manager, while SDD tooling keeps using pinned `npx`/Node scripts and no npm manifest for SDD.
- **App structure** -> decision: `App.tsx` shell/model/actor/navigation; `TablePage`, `CardPage`, `FormPage` components; `api.ts` typed fetch client; `conditions.ts` evaluator; `styles.css`; Vite proxy `/api`/`/health` -> `http://127.0.0.1:3000`; `VITE_API_BASE` optional override.
- **Actor handling** -> decision: top-bar actor input persisted in `localStorage["dadl.actor"]`; `?actor=` query parameter seeds/overrides initial actor; entity requests include `X-DADL-Actor` only when non-empty; 401/403/409/422 errors shown as banners with code/message.
- **Conditions** -> decision: `visible_when` evaluated client-side against `{...record.fields, ...record.computed}`; form drafts use typed draft values; missing values treated as null; `eq/ne/lt/lte/gte/gt/in/isnull` semantics match backend query/filter types.
- **Table behavior** -> decision: filters rendered from page filter definitions; operator select per declared operators; empty input skips filter; `isnull` uses boolean select; `in` input is comma-separated list typed by field; fetch via `POST /api/entities/{entity}/query` with ANDed filters and limit/offset pagination.
- **Actions** -> decision: create/edit require target form page; view opens card target; delete calls DELETE with version directly and refreshes; back navigates target/default; labels default by kind if omitted; condition hides action per record.
- **Forms** -> decision: inputs by model field type; enum select from values; reference select loads target entity list first 100 records (falls back to UUID text); visible fields only submitted; empty input -> null; create uses POST, edit PATCH with version; success navigates to entity card page if declared else cancel/default.
- **Static hosting** -> decision: `dadl-runtime --web-dir <dir>` validates directory at startup, serves with `tower-http` ServeDir + index.html fallback; API router takes precedence; `Runtime::router_with_web_dir` available for tests/library.
- **Docs** -> decision: new `docs/web-runtime.md` with dev/build/static hosting/Issue Tracker walkthrough; README link/usage; docs/runtime.md `--web-dir`; docs/data-engine status.
- **Out of scope** -> decision: Studio, themes/custom components, token login UI, E2E browser automation; component tests with stateful fake API cover behavior.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Studio visual editor | Authoring UX | Stage 9 follow-up | architect |
| Token/login UI and actor picker | Real auth UX | Manual actor UUID input in this slice | architect |
| Browser E2E/matrix | Cross-browser regressions | Component tests + Vite build; E2E deferred | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
