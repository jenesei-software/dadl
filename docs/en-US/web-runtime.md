---
navTitle: "Web runtime"
---

# DADL Web Runtime

`apps/web-runtime` is the React + TypeScript UI Runtime for DADL. It loads the
`ApplicationModel` (including `views`) from `GET /api/model` and renders navigation,
table pages, card pages, and form pages against the existing Runtime HTTP API.

## Stack and workspace

- Frontend workspace: `pnpm-workspace.yaml`, root `package.json` scripts, and
  `apps/web-runtime` (React 19, TypeScript, Vite, Vitest + Testing Library).
- SDD tooling still uses only pinned `npx`/Node scripts; frontend dependencies are
  application dependencies locked by `pnpm-lock.yaml`.
- Browser entry: `src/main.tsx` -> `App` -> `TablePage` / `CardPage` / `FormPage`.
- API client: `src/api.ts` (`DadlApi`, structured `ApiRequestError`).
- Condition evaluator: `src/conditions.ts` (`visible_when`).
- Vite dev server proxies `/api` and `/health` to `http://127.0.0.1:3000`.

## Commands

Install frontend dependencies once:

```bash
pnpm install
```

Run frontend checks and build:

```bash
pnpm --dir apps/web-runtime test
pnpm --dir apps/web-runtime build
```

Run the dev server (API runtime must listen on `127.0.0.1:3000`):

```bash
pnpm --dir apps/web-runtime dev
```

or from the repository root:

```bash
pnpm web:dev
pnpm web:test
pnpm web:build
```

## Quick start with `dadl dev`

```bash
pnpm install
cargo run -p dadl-cli -- dev --bind 127.0.0.1:3100
```

`dadl dev` builds this app when `apps/web-runtime/dist` is missing, starts PostgreSQL
via `compose.yaml` when needed, seeds the demo actor, and prints the URL and actor
UUID. The manual steps below show the underlying pieces and options.

## Serving the built UI with the runtime

Build the frontend, then start `dadl-runtime` with `--web-dir`:

```bash
pnpm --dir apps/web-runtime build
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 \
  --web-dir apps/web-runtime/dist
```

The runtime serves built assets from `--web-dir` with SPA fallback to `index.html`
for non-API paths while `/health`, `/api/model`, and entity API routes keep precedence.
Startup fails if `--web-dir` does not exist. Without `--web-dir` the API behavior is
unchanged.

## Actor and permissions

`examples/issue-tracker/dadl.yaml` declares `permissions`, so entity endpoints need
`X-DADL-Actor: <user-record-uuid>` or a runtime bearer token. The web runtime:

- provides **Actor (UUID)**, **Bearer token**, and **Refresh token** inputs in the
  top bar; **Apply** persists them to `localStorage["dadl.actor"]` /
  `localStorage["dadl.token"]` / `localStorage["dadl.refresh_token"]` and triggers a
  reload of the current page;
- also accepts `?actor=<uuid>` / `?token=<token>` / `?refresh_token=<token>` in the
  URL as initial credentials;
- **Refresh** posts the refresh token to `/api/auth/refresh`, stores the rotated
  access/refresh tokens, and switches subsequent requests to the new bearer token;
  **Sign out** posts the current access token to `/api/auth/revoke` and clears the
  token/actor inputs and localStorage credentials;
- sends `Authorization: Bearer <token>` on entity API requests when a token is set
  (token takes precedence over `X-DADL-Actor`); otherwise sends `X-DADL-Actor` only
  when the actor value is non-empty;
- displays structured API errors (for example `401 UNAUTHENTICATED`,
  `403 FORBIDDEN`, `409 INVALID_TRANSITION`, `422 WORKFLOW_VIOLATION`) in a banner,
  including refresh/sign-out failures.

Bearer/refresh tokens are issued with `dadl token --actor <uuid> --secret <secret>`
(add `--refresh` for a refresh token; see `docs/runtime.md`). Token storage uses
localStorage like the actor field; use short TTLs/trusted clients in production.

When the runtime has hosted OIDC login configured (`--oidc-client-id` +
`--oidc-redirect-uri` + endpoints/discovery; see `docs/runtime.md`), the UI fetches
`GET /api/auth/oidc/config` and shows **Sign in with OIDC**. Clicking it generates a
state and PKCE S256 verifier/challenge (stored in
`sessionStorage["dadl.oidc.session"]`) and redirects to the IdP authorization
endpoint with `response_type=code`, `client_id`, `redirect_uri`, `scope`, `state`,
`code_challenge`, and `code_challenge_method=S256`. On callback (`?code=&state=`), it
validates state, calls `POST /api/auth/oidc/exchange` with the stored verifier/redirect
URI, stores returned access/refresh tokens in localStorage, removes callback params
from the URL, and surfaces OIDC errors/state mismatches without storing tokens.
Alternatively paste an OIDC JWT or obtained access token into the Bearer token field
(runtime verifies it via JWKS).

Seed initial actor/role records after the runtime has created the schema (the schema
for `application.id: issue-tracker` is `dadl_issue_tracker`):

```sql
INSERT INTO dadl_issue_tracker.role (_id, name) VALUES
  ('11111111-1111-1111-1111-111111111111', 'admin'),
  ('22222222-2222-2222-2222-222222222222', 'member')
ON CONFLICT (_id) DO NOTHING;

INSERT INTO dadl_issue_tracker.user (_id, name, email, role) VALUES
  ('33333333-3333-3333-3333-333333333333', 'Root', 'root@example.com',
   '11111111-1111-1111-1111-111111111111')
ON CONFLICT (_id) DO NOTHING;
```

Then enter `33333333-3333-3333-3333-333333333333` in the Actor box (or open
`http://127.0.0.1:3000/?actor=33333333-3333-3333-3333-333333333333`).

## Issue Tracker walkthrough

1. Start PostgreSQL and `dadl-runtime` as shown above, then seed the admin actor/role.
2. Open the UI and apply the admin actor UUID. Navigation shows **Issues**,
   **Projects**, **Comments**, **Users**, and **Roles**.
3. **Issues** table:
   - shows `title`, `status`, `priority`, computed `project_label`/`assignee_label`/
     `display`, and the conditional `resolution` column (visible when a done issue is
     present);
   - filters: `Status` (`eq`/`ne`/`in`/`isnull`), `Title` (`eq`/`ne`), `Assignee`
     (`isnull`), applied through `POST /api/entities/issue/query` with pagination;
   - actions: **New Issue** (top), and per-row **Open**, **Edit**, **Delete** (Delete
     is hidden for `done` issues by `visible_when`).
4. **New Issue** opens the form with title, assignee, project, priority, status, and
   conditional resolution. Initially `resolution` is hidden; selecting `status = done`
   reveals it. Submitting sends only visible fields via `POST /api/entities/issue`;
   omitted/null status starts in workflow state `open`.
5. **Edit** opens the form with the record values and version. A rejected state
   transition shows the backend error (for example `INVALID_TRANSITION` or
   `WORKFLOW_VIOLATION`); a valid transition updates the record and navigates to the
   card view. `in_progress -> done` applies the workflow `set: resolution = done`.
6. **Open** renders the card with stored + computed fields, conditional `resolution`,
   and actions **Edit**, **Delete** (hidden for done), **Back**.
7. **Projects** table/form/card manage project `name`, `description`, `owner`,
   `status`, and computed `owner_label` with status/name filters.
8. **Comments** table/form/card manage `body`, `issue`, `author`, computed
   `author_label`/`summary`, with issue/author `isnull` filters.
9. **Users** / **Roles** pages list records and open create/edit forms; reference
   fields load target records in a select (falling back to UUID input if unavailable).

## Behavior details

- **Themes and design tokens**: `views.theme.mode` (`light`/`dark`/`system`, default
  `system`) and `views.theme.tokens` are applied to the app shell as
  `data-theme="light|dark"` and inline `--dadl-<token>` CSS custom properties
  overriding built-in light/dark defaults. The top-bar **Theme** selector
  (`System`/`Light`/`Dark`) overrides the model/default preference and persists in
  `localStorage["dadl.theme"]`; `system` follows `prefers-color-scheme`.
- **Custom components and nested layouts**: `views.components` declares reusable
  display panels bound to an entity; card/form pages can render recursive `sections`
  (`layout`: `stack`/`grid`/`columns`) containing fields, same-entity component panels
  (`aria-label="Component <name>"`), and nested sections. Card sections may display
  stored/computed fields; form section fields participate in `visible_when`, draft
  initialization, required payload submission, and validation like top-level fields
  (deduplicated when the same field appears in both).
- **Permission hints:** when `/api/auth/me` reports `permissions_enabled`, the top bar
  shows a `Role: <role>` badge (or `Role: not signed in`). Static role/action hints
  disable denied create/view/edit/delete action buttons (`New Issue`, row/card
  actions, form submit) with a descriptive `title` and render a visible
  `Permission hints` summary listing denied actions (for example `Role admin cannot
  delete issue`). Allowed actions stay enabled; `where` conditions remain enforced by
  the server. If `/api/auth/me` is unavailable/404 or permissions are disabled, no
  hints are shown and behavior is unchanged.
- **Navigation**: sidebar items from `views.navigation`; startup renders
  `views.default`.
- **Tables**: columns use `label` or humanized field names; cell values combine stored
  `fields` and `computed`; `visible_when` is evaluated per record for columns and
  actions (column header hidden if no row satisfies it).
- **Filters**: operator selects use the declared operators; empty inputs are skipped;
  `in` accepts comma-separated values; `isnull` uses null/not-null choice; typed values
  are converted from model field types before querying.
- **Cards**: fields and actions respect `visible_when`; values format null as `—`,
  booleans as `true`/`false`, objects as JSON. Cards also expose **History** (loads
  `GET /api/entities/{entity}/{id}/history` and renders from/to/actor/role/occurred_at
  transition rows) and **Export CSV** (fetches `?format=csv` with the current
  credentials and downloads `<entity>-<id>-history.csv` via a Blob). History loading
  and export errors render in the card error banner; the record itself stays visible.
- **Forms**: inputs by model type (`string`/`email`/`text`/`integer`/`decimal`/
  `boolean`/`date`/`datetime`/`enum`/`reference`); reference selects load up to 100
  target records; `visible_when` follows live draft values (using record computed
  values on edit); hidden fields are omitted from the payload; empty inputs map to
  `null`; edit `PATCH` includes `version`; success opens the entity card view if one
  is declared, otherwise the cancel/default page.
- **Actions**: `create`/`edit` navigate to target form (edit carries record id/mode);
  `view` opens target card; `delete` calls `DELETE ...?version=n` and refreshes or
  navigates back; `back` goes to its target or fallback view.
- **No views**: if `/api/model` has no `views` section, the app shows an explanatory
  empty-state message.

## Tests and limitations

- Component tests (`src/App.test.tsx`) use a stateful fake API to verify model
  loading, actor 401 flow and header propagation, table computed values/conditions,
  typed filters, pagination, create/edit forms with conditional fields and workflow
  error display, card actions/delete/back, record history panel/CSV export, the
  no-views state, OIDC PKCE redirect/callback exchange/error handling, theme
  modes/tokens, custom components/nested sections, and role/permission hints.
- Rust tests (`crates/dadl-runtime/tests/web_hosting.rs`) verify static asset serving,
  SPA fallback, API precedence, and missing-directory startup failure.
- Browser E2E (`e2e/web-runtime.spec.ts`) runs with Playwright:
  `pnpm --dir apps/web-runtime e2e` builds the SPA, starts the deterministic fixture
  server (`e2e/fixture-server.mjs` serving `dist/` plus mock model/auth/entity/history
  endpoints), and drives real Chrome through refresh-token login/localStorage,
  table/card navigation, History panel, CSV download, and sign-out. Playwright uses
  the system Chrome channel by default; override with `PLAYWRIGHT_CHANNEL` (for
  example `chromium` after installing browsers).
- Out of scope in this slice: DADL Studio visual editor, repeatable/dynamic
  cross-entity custom components, per-record `where` permission hint previews, and
  E2E against a live PostgreSQL runtime/live IdP.
