## Goal

Implement the Stage 8 UI Runtime: a React + TypeScript web application under
`apps/web-runtime` that loads `views` from `/api/model` and renders navigation,
tables, forms, cards, typed filters, actions, and conditional elements against the
Runtime HTTP API, plus static hosting from `dadl-runtime --web-dir` and Issue Tracker
walkthrough documentation.

## Context

Declarative view definitions (`views`) are implemented and validated by the analyzer,
and `/api/model` exposes them. The Repository has no frontend application yet. Stage 8
of `docs/concept.md` requires a React Runtime consuming view descriptions from the
Application Model and rendering tables, forms, cards, navigation, filters, actions,
and conditional elements.

This change creates the pnpm frontend workspace and `apps/web-runtime` React app,
wires it to the existing API (including `X-DADL-Actor` permissions and workflow
errors), adds component tests with Vitest/Testing Library, and optional static file
hosting in `dadl-runtime` so the built app can be served same-origin with the API.

## In scope / out of scope

### In scope

- Frontend workspace: `pnpm-workspace.yaml`, root minimal `package.json` scripts,
  `apps/web-runtime` with React + TypeScript + Vite + Vitest.
- App behavior:
  - load `/api/model`, show application name, navigation items, actor input
    (`X-DADL-Actor`, localStorage/`?actor=`), loading and structured API errors;
  - render `table` pages: columns (computed/label/`visible_when`), typed filter
    controls driven by view filters/operators, query via
    `POST /api/entities/{entity}/query`, pagination, row/global actions
    (`create`/`view`/`edit`/`delete`/`back`);
  - render `card` pages: fields incl. computed with conditions, actions;
  - render `form` pages: typed inputs (string/email/text/enum/integer/decimal/
    boolean/date/datetime/reference select), `visible_when` on live draft values,
    create POST and edit PATCH with version, cancel navigation, API error display,
    success navigation to entity card or cancel/default view;
  - condition evaluator for `visible_when` (`eq/ne/lt/lte/gt/gte/in/isnull`);
  - graceful message when model has no `views`.
- `dadl-runtime` optional `--web-dir <dir>` static hosting with SPA fallback and API
  route precedence, plus tests.
- Vite dev server proxy `/api` and `/health` to `http://127.0.0.1:3000`.
- Tests: Vitest/Testing Library component tests with stateful fake API covering
  navigation, table/filter/conditional elements, forms/actions/workflow errors, cards,
  delete/back, actor auth flow; production build; Rust web hosting tests.
- Docs: new `docs/web-runtime.md`, README usage/docs link, `docs/runtime.md` `--web-dir`
  section, `docs/data-engine.md` status.

### Out of scope

- DADL Studio visual editor, drag/drop builder, themes/custom components, nested
  layout system, i18n.
- Token/JWT login UI, record/field-level policy hints in UI (backend errors still shown).
- Browser E2E automation (component/API tests and production build cover this slice).
- React Native/desktop packaging.

## Acceptance criteria

- [ ] `apps/web-runtime` builds with TypeScript + Vite and passes Vitest tests.
- [ ] App loads `/api/model`, renders navigation and views pages, evaluates
  `visible_when`, filters via query endpoint, performs create/edit/delete actions,
  sends `X-DADL-Actor`, and displays API errors.
- [ ] `dadl-runtime --web-dir` serves built assets/index fallback while API routes
  remain functional; Rust tests cover it.
- [ ] Docs (`docs/web-runtime.md`, README, `docs/runtime.md`, `docs/data-engine.md`)
  document running the Issue Tracker UI/API end-to-end and deferred work.
- [ ] Existing workspace tests, new frontend tests, fmt/clippy, and SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-web-runtime`: React UI runtime behavior over declarative views and Runtime API.

### Modified Capabilities

- `dadl-runtime-api`: optional static web hosting via `--web-dir`.

## Assumptions

- pnpm workspace is the frontend application stack (concept §9); SDD tooling still
  uses only pinned `npx` and Node scripts. No MDX/CSS framework needed.
- Default API base is same-origin (`/api`); Vite dev proxy forwards to runtime; static
  build is served by `dadl-runtime --web-dir`.
- Actor is supplied manually in the UI top bar and persisted in localStorage
  (`dadl.actor`), with `?actor=` query support; initial admin/member records are seeded
  directly in storage as documented in `docs/runtime.md`.
