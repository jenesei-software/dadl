# dadl-web-runtime Specification

## Purpose

Define the DADL React web runtime: model-driven shell, table/card/form rendering,
filters, actions, conditional elements, actor handling, and API error behavior.

## Requirements

### Requirement: Model-driven shell and actor handling

The web runtime SHALL fetch `/api/model`, render the application name, navigation
items and the configured default/page views, send `X-DADL-Actor` on entity requests
when configured (localStorage or `?actor=`), and display loading and structured API
error messages. Models without `views` MUST show a clear empty-state message rather
than failing.

#### Scenario: Model loads with navigation and actor

- **WHEN** the app starts and `/api/model` returns views and entity metadata
- **THEN** application name, navigation items, default page, and actor input render and entity calls include the actor header

#### Scenario: Authorization or validation error is shown

- **WHEN** the API returns a structured error such as 401 `UNAUTHENTICATED` or 409 `INVALID_TRANSITION`
- **THEN** the UI displays the error code/message without losing the current state

#### Scenario: Model without views shows empty state

- **WHEN** `/api/model` contains no `views` section
- **THEN** the app renders an explanatory message instead of crashing

### Requirement: Table and card rendering with filters and conditions

Table pages SHALL render declared columns using stored and computed values, evaluate
`visible_when` for columns/fields/actions against record fields plus computed values,
render typed filter controls with declared operators, query
`POST /api/entities/{entity}/query` with ANDed active filters and pagination, and
render actions (`create`, `view`, `edit`, `delete`, `back`). Card pages SHALL render
declared fields and actions with record values and conditions.

#### Scenario: Table renders computed values and conditional elements

- **WHEN** a table page loads records with computed values and conditional columns/actions
- **THEN** declared columns render labels/values and hidden columns/actions are omitted per `visible_when`

#### Scenario: Typed filter query and pagination update the table

- **WHEN** a user sets a filter value/operator or changes page
- **THEN** the table sends the typed filter/pagination to the query endpoint and renders the returned page/total

#### Scenario: Card shows details and actions navigate or mutate

- **WHEN** a user opens a card page and triggers view/edit/delete/back actions
- **THEN** fields including computed values render conditionally and actions navigate or delete via the API

### Requirement: Forms and write actions

Form pages SHALL render declared stored fields with type-appropriate inputs (enum
select, boolean checkbox, numeric/string/date inputs, reference selection), evaluate
`visible_when` against live draft values, create records with `POST`, update with
`PATCH` including record `version`, omit hidden fields, display API errors, and
navigate to the entity card or cancel/default page on success. Delete actions SHALL
call `DELETE` with the record version.

#### Scenario: Create form submits typed payload

- **WHEN** a user fills visible form fields and submits a create form
- **THEN** a typed `POST` payload is sent and the app navigates to the created record view or list

#### Scenario: Edit form sends version and shows workflow rejection

- **WHEN** a user edits a record and submits a transition rejected by the API
- **THEN** the `PATCH` includes `version` and the structured workflow error is displayed with data unchanged

#### Scenario: Conditional form fields follow draft state

- **WHEN** a `visible_when` condition's field changes in the form draft
- **THEN** conditional fields appear or disappear and hidden fields are excluded from the submitted payload

### Requirement: Web runtime bearer token credentials

The web runtime SHALL accept a bearer token via `?token=`, `localStorage` key
`dadl.token`, or a "Bearer token" input with Apply; when set, API requests MUST send
`Authorization: Bearer <token>` instead of `X-DADL-Actor`. Clearing the token MUST
restore actor-header behavior and localStorage persistence must be maintained.

#### Scenario: Token header is sent from UI input

- **WHEN** a user enters a token and clicks Apply and the app queries entity data
- **THEN** requests include `Authorization: Bearer <token>`, the token is stored in localStorage, and entity data renders

#### Scenario: Token from storage/query works and actor fallback remains

- **WHEN** `dadl.token` is present (or token is omitted) and requests run
- **THEN** bearer token is used when present, otherwise existing `X-DADL-Actor` behavior remains unchanged

### Requirement: Record history UI and CSV download

The web runtime card page SHALL provide a History action that fetches record history
via `GET /api/entities/{entity}/{id}/history`, renders chronological transition rows
(from, to, actor, occurred_at), and an Export CSV action that requests
`?format=csv` with the same credentials and downloads the CSV payload. Loading and
API errors MUST be surfaced in the page without breaking record display.

#### Scenario: Card page shows transition history

- **WHEN** a user opens a record card and activates History
- **THEN** the UI requests the history endpoint with current credentials and displays transition rows including from/to states and actor/timestamp

#### Scenario: Export CSV downloads authenticated payload

- **WHEN** a user activates Export CSV on the card page
- **THEN** the UI requests `?format=csv` with the current Authorization/actor credential and saves the returned CSV as a file while surfacing errors on failure

### Requirement: Web runtime refresh and sign-out

The web runtime SHALL provide Refresh token input and Refresh/Sign out actions: Refresh
calls `POST /api/auth/refresh` with the refresh token, stores/uses the returned access
and rotated refresh tokens, and clears credentials on 401 responses; Sign out calls
`POST /api/auth/revoke` with the current access token and clears local actor/token
credentials. Errors (including 401) MUST be surfaced in the error banner.

#### Scenario: Refresh exchanges and stores rotated tokens

- **WHEN** a user supplies a refresh token and clicks Refresh
- **THEN** the UI posts the refresh token, stores the returned access/refresh tokens, and subsequent entity requests use the new bearer token

#### Scenario: Sign out revokes and clears credentials

- **WHEN** a user clicks Sign out with an access token configured
- **THEN** the UI sends the bearer token to `/api/auth/revoke` and clears token/actor inputs and localStorage values

### Requirement: Browser E2E coverage

The web runtime SHALL include a Playwright E2E suite runnable with
`pnpm --dir apps/web-runtime e2e` against the built SPA using a deterministic fixture
API. The suite MUST exercise refresh-token login, entity table/card display, workflow
history panel, authenticated CSV download, and sign-out clearing stored credentials.

#### Scenario: E2E auth, history export, and sign-out flow

- **WHEN** the Playwright suite starts the built app and the user refreshes with a valid refresh token, opens a record card, views history, exports CSV, and signs out
- **THEN** the table/card/history render, CSV downloads with the expected filename, localStorage tokens are populated then cleared, and requests carry the refreshed bearer token

### Requirement: CI browser E2E coverage

Repository CI web job MUST install Playwright Chromium and run
`pnpm --dir apps/web-runtime e2e` with `PLAYWRIGHT_CHANNEL=chromium` after building
the SPA, exercising refresh login/history/CSV/sign-out against the fixture API.

#### Scenario: CI executes browser E2E suite

- **WHEN** the web CI job runs on GitHub Actions
- **THEN** it installs Chromium, runs the Playwright suite successfully, and fails the job on E2E failures

### Requirement: Hosted OIDC sign-in redirect flow

When OIDC login config is enabled, the web runtime SHALL show **Sign in with OIDC**
and redirect with state plus PKCE S256 verifier/challenge (sessionStorage), then on
callback validate state, exchange the code via the runtime, store tokens, clean
callback params, and surface errors without storing tokens on failure.

#### Scenario: OIDC sign-in redirects and completes callback

- **WHEN** the user clicks Sign in with OIDC and the IdP redirects back with matching state and code
- **THEN** the redirect contains code-flow/PKCE/state parameters, callback exchanges the stored verifier, stores returned tokens in localStorage, and removes callback query params/session state

#### Scenario: OIDC callback errors are surfaced safely

- **WHEN** the callback returns an error, mismatched/missing state, or exchange fails
- **THEN** the UI shows an error banner, does not store tokens, and clears temporary OIDC session state

### Requirement: Web runtime theme tokens and selector

The web runtime SHALL apply `views.theme.mode` (default system) and
`views.theme.tokens` as `data-theme` and `--dadl-<token>` CSS variables with built-in
light/dark defaults. A top-bar Theme selector MUST switch System/Light/Dark and
persist selection in `localStorage["dadl.theme"]`.

#### Scenario: Apply theme mode and token variables

- **WHEN** a model declares theme mode/tokens and the user opens the app or changes the Theme selector
- **THEN** the app shell exposes matching `data-theme` and `--dadl-*` variables and the selection persists in localStorage

### Requirement: Web runtime components and nested layouts

Card/form pages SHALL render recursive `sections` layouts (`stack`/`grid`/`columns`)
with display fields, same-entity reusable component panels, and nested sections. Form
section fields MUST follow `visible_when`, draft initialization, and submit payload
semantics with top-level fields.

#### Scenario: Render components, nested sections, and sectioned form fields

- **WHEN** a user opens a card with sections/components or uses a form whose section fields are conditional
- **THEN** nested layout classes/content render for cards, and form section fields appear when conditions hold and submit in the payload

### Requirement: Web runtime role and action permission hints

Web runtime SHALL fetch `GET /api/auth/me` when actor/token credentials change, show a
top-bar role hint when permissions are enabled, and apply advisory action hints:
table/card/form create/view/edit/delete buttons whose mapped static permission is
denied MUST be disabled with a descriptive `title` and a visible hint summary, while
unavailable identity responses or models without permissions keep existing behavior.

#### Scenario: Permissions show role badge, hints, and disabled actions

- **WHEN** a permissions-enabled model loads with an authenticated role denied some actions or identity is unavailable
- **THEN** the role badge and visible denied-action hints render, denied buttons are disabled with titles, allowed actions remain enabled, and unavailable identity leaves buttons unchanged
