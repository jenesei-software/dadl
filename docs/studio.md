# DADL Studio

`apps/studio` is the browser editor for DADL models (Stage 9 Developer Experience).
It validates source live through local runtime dev endpoints, shows diagnostics and a
model inspector, visualizes computed-field dependency graphs, and includes an
expression debugger.

## Stack and workspace

- React 19 + TypeScript + Vite + Vitest, part of the root pnpm workspace
  (`pnpm-workspace.yaml`).
- Root scripts: `pnpm studio:dev`, `pnpm studio:build`, `pnpm studio:test`.
- Vite dev server listens on port `5174` and proxies `/api` and `/health` to the
  runtime at `http://127.0.0.1:3000`.
- Production build (`apps/studio/dist`) can be served same-origin by
  `dadl-runtime --web-dir apps/studio/dist`.

## Quick start with `dadl dev`

```bash
pnpm install
cargo run -p dadl-cli -- dev --ui studio --bind 127.0.0.1:3101
```

`dadl dev --ui studio` builds `apps/studio/dist` when missing, starts the runtime/dev
API (and PostgreSQL via `compose.yaml` when needed), and serves Studio at the printed
URL. Add `--watch` to hot-reload runtime schema/computed state when the model file
changes (`docs/runtime.md`). The development commands below describe the underlying
pieces.

## Commands

Install frontend dependencies once:

```bash
pnpm install
```

Run checks/build:

```bash
pnpm --dir apps/studio test
pnpm --dir apps/studio build
```

Development loop (runtime API on port 3000, Studio on 5174 with HMR):

```bash
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 \
  --dev-endpoints

pnpm --dir apps/studio dev
```

Production-style single origin (build once, serve UI + API together):

```bash
pnpm --dir apps/studio build
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 \
  --web-dir apps/studio/dist
```

Open `http://127.0.0.1:3000/` (static build) or `http://127.0.0.1:5174/` (Vite dev).

## Runtime dev API

Studio calls unauthenticated local developer endpoints. They are disabled by default
in `dadl-runtime` and enabled with `--dev-endpoints` (`dadl dev --ui studio` enables
them automatically). They are intended for local development/Studio only and are
independent of the active model permissions/actor header. Do not expose `/api/dev/*`
publicly without adding an access boundary.

| Method | Path | Purpose |
|---|---|---|
| `GET` | `/api/dev/templates` | Embedded template list `{templates: [{name, description, source}]}` |
| `POST` | `/api/dev/check` | Analyze source: `{source, format?}` -> `{valid, diagnostics, model, inspect}` |
| `POST` | `/api/dev/graph` | Dependency graph: `{source, format?}` -> `{valid, diagnostics, graph, error?}` |
| `POST` | `/api/dev/eval` | Evaluate expression: `{source, format?, entity, expression, context?}` -> `{valid, diagnostics, result, error}` |
| `POST` | `/api/dev/migrate/preview` | Preview schema plan: `{source, format?, backfills?}` -> `{valid, diagnostics, up_to_date, active_version, migrations, plan}` (no mutation) |
| `POST` | `/api/dev/migrate/apply` | Apply schema plan: `{source, format?, backfills?, allow_destructive?}` -> preview fields + `{applied, migration}` |

- `format` accepts `yaml`/`yml` or `json` (default `yaml`).
- Migration endpoints act on the running runtime's configured storage/app schema; the
  model application id must match the runtime (`400 MIGRATION_APP_MISMATCH` otherwise).
  `backfills` is a JSON object keyed by `entity.field` with JSON scalar values
  (string/boolean/integer/decimal-as-number/null); destructive changes require
  `allow_destructive: true` on apply (`409 MIGRATION_REQUIRED` otherwise). Preview
  never mutates storage; apply swaps active model/computed snapshots and returns the
  applied migration record.
- Invalid models return HTTP 200 with `valid:false` and diagnostics; `model`/`inspect`
  or `graph`/`result` are null.
- `eval` on a valid model with an expression/context error returns `valid:false`,
  empty diagnostics, `result:null`, and `error:{code,message}` (for example
  `DADL_UNKNOWN_ENTITY`, `DADL_INVALID_EXPRESSION`, `DADL_EVAL_ERROR`,
  `DADL_INVALID_CONTEXT`).
- Malformed requests return HTTP 400 with `{error:{code,message}}` codes
  `INVALID_JSON`, `INVALID_BODY`, or `INVALID_FORMAT`.
- `inspect` is the `dadl-devtools` `InspectReport`; `graph` is the `GraphReport`;
  `result` is the `EvalReport` (type/references/value).

## Studio features

- **Templates and files:** on startup Studio fetches `/api/dev/templates` and loads
  `issue-tracker` (or the first template). Select another template and click **Load
  Template**, or open a local `.yaml`/`.yml`/`.json` file; the format select switches
  to `json` for `.json` files. (Browser file writing is out of scope; copy/paste or
  save manually.)
- **Live validation:** editing source or changing format debounces
  `POST /api/dev/check` (150 ms); the status badge shows `Model valid`,
  `N error(s)`, or request errors.
- **Diagnostics panel:** lists each diagnostic's code, path, and message, or `Model is
  valid.`; invalid models clear the inspector/graph panels.
- **Model inspector:** shows application metadata/counts, entities with fields
  (type/required/unique/target/values/default/computed), permissions policies,
  workflows with transitions/roles/set actions, and views pages/navigation.
- **Dependency graph:** for valid models calls `/api/dev/graph` and renders each entity
  as an SVG diagram with computed nodes and dependency lines, plus evaluation order and
  an accessible list of `field = expression`, dependencies, and external inputs.
- **Expression debugger:** choose entity, enter expression and JSON context, click
  **Evaluate** to call `/api/dev/eval`. It displays result JSON, type, and references
  or structured errors; invalid context JSON/object shape is reported locally before
  making a request. Referenced computed fields are evaluated automatically unless
  supplied in the context.
- **Schema migrations:** the **Schema migrations** panel provides a backfill JSON
  input (`{"entity.field": value}`) and **Allow destructive changes** checkbox.
  **Preview migration** calls `/api/dev/migrate/preview` and shows up-to-date status
  or plan version/hash/changes (with destructive warnings); **Apply migration** calls
  `/api/dev/migrate/apply` and is disabled until a fresh preview for the current
  source/format/backfills exists (and destructive opt-in is checked when needed).
  Invalid backfill JSON/object shape is reported locally before requests.

## Walkthrough with Issue Tracker template

1. Start the runtime and Studio as above; the Issue Tracker template loads and shows
   `Model valid`.
2. Inspector shows 5 entities (`role`, `user`, `project`, `issue`, `comment`),
   23 fields, 6 computed expressions, permissions policies for all entities, workflow
   transitions, and 13 view pages.
3. Dependency graph shows entity `issue` (`display`, `assignee_label`,
   `project_label`), `project` (`owner_label`), and `comment` (`author_label`,
   `summary`) with their external inputs such as `title`, `status`, `owner.name`,
   `project.name`, `author.name`, and `body`.
4. Edit the model source: for example change `version: 1` to `version: 2` to see
   `DADL_INVALID_VALUE` at `version`, then restore it.
5. Expression debugger: entity `issue`, expression
   `concat(title, " [", coalesce(status, "open"), "]")`, context
   `{"title":"Fix","status":"open"}` -> result `"Fix [open]"`, type `string`.
   Try `assignee.name` with context `{"assignee":null}` or `coalesce(assignee.name,
   "Unassigned")` to see reference null-shape handling.

## Tests and limitations

- `apps/studio/src/App.test.tsx` uses a stateful fake API to cover template loading,
  live validation, diagnostics, inspector, SVG/list graph rendering, template/file
  loading, expression evaluation success/tool errors, local invalid-context
  validation, and migration preview/apply with backfill/destructive opt-in and local
  invalid backfill JSON validation.
- Runtime dev endpoints (including migration preview/apply, backfill values,
  destructive guard, app-id mismatch, and no-op behavior) are covered by
  `crates/dadl-runtime/tests/dev_api.rs`.
- Production build and static hosting are verified with `pnpm --dir apps/studio build`
  and the existing `--web-dir` hosting tests.
- Limitations: no browser save-to-disk/multi-file workspace, no LSP/autocomplete,
  no breakpoint debugger; migration endpoints target the runtime's configured
  storage/app schema only (use `dadl migrate` for other database targets) and dev
  endpoints require `--dev-endpoints` plus optional `--dev-token`; use
  `--watch-model` for file-driven hot reload (Vite HMR covers Studio UI).
