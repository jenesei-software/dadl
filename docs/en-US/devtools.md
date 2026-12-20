---
navTitle: "Developer tools"
---

# DADL Developer Tools

`dadl-devtools` (`crates/dadl-devtools`) provides model inspection, computed-field
dependency graphs, expression debugging, and project templates shared by the `dadl`
CLI and the Runtime dev API used by DADL Studio.

## `dadl check`

Validate a YAML/JSON model (existing command):

```bash
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --format json
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --print-model
```

## `dadl plugins` — plugin registry and lock metadata

List registered plugin manifests or resolve a model's plugin declarations/lock hash:

```bash
cargo run -p dadl-cli -- plugins
cargo run -p dadl-cli -- plugins --format json
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --format json
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --write-lock
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --frozen
```

All plugin-aware commands (`check`, `build`, `plugins`, `inspect`, `graph`, `eval`,
`dev`) accept repeatable global `--plugin-dir <dir>` to add external JSON manifests and
`sha256:`-verified `.wasm` artifacts to the registry. External modules are compiled and
executed sandboxed (`dadl-plugin-wasm`): validation/component hooks run with fuel/memory
limits, permission-gated `env_read`/`fs_read` host imports, and fail with
`DADL_INVALID_PLUGIN`/`DADL_WASM_PLUGIN_ERROR` diagnostics.

Without `--model`, human output lists each plugin `id@version`, description,
sections/includes/requires (plus `permissions`/`integrity` for external plugins); JSON
emits `{ "plugins": [manifest...] }`. With `--model`,
the model document is parsed and its `plugins` declarations are resolved against the
standard registry (preset/dependency expansion) and output includes resolved plugins
and `lock_hash` (`sha256:...` over platform/ABI/schema versions, dependency constraints,
and ordered plugin id/version/config/permissions/integrity material). With `--model`,
`--write-lock` writes/updates `dadl.lock` beside the model (or at `--lockfile <path>`),
`--check-lock` (alias `--frozen`) requires a current valid lockfile without writing, and
an existing sibling `dadl.lock` is verified automatically by `dadl plugins --model`,
`check`, `build`, `dev`, and runtime `load_model`. Resolution/lock errors print
diagnostics (human path/message/code or JSON `{valid:false,diagnostics}`) and exit `1`.

## `dadl build` — static site output

Build a model using the site plugin (`@dadl/plugin-site` / `@dadl/preset-site`):

```bash
cargo run -p dadl-cli -- build examples/site/dadl.yaml --out dist
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist --format json
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist-site --base-path /dadl
```

The command validates the model with plugin gating, renders site routes/pages and head/
body HTML including plugin component nodes (`particle_wordmark` from
`@dadl/plugin-particle-wordmark` contributes markup, head tags, and CSS/JS assets),
writes inline/file/component assets, then builds `docs` Markdown pages
(sidebar/TOC/link routing/docs.css) via `@dadl/plugin-docs` when `docs` is declared.
When the site declares `not_found: <page>`, `<out>/404.html` is rendered and listed in
the merged report; `dadl-runtime --web-dir <out>` serves it with status 404 for unknown
non-API paths. Invalid models, missing site/docs capabilities or sections, unknown
components, invalid wordmark props, unsafe paths, and missing asset/source files exit
`1` with diagnostics. `--base-path <PATH>` prefixes root-relative site/docs URLs for
subpath hosting without changing output paths; invalid values fail before writes. See
`docs/site.md`, `docs/docs-plugin.md`, and `docs/wordmark-plugin.md` for schemas.

## `dadl dev` — one-command demo bootstrap

Start model + PostgreSQL + UI + seeded demo actor in one command:

```bash
pnpm install
cargo run -p dadl-cli -- dev --bind 127.0.0.1:3100
```

Flow:

- Model defaults to `./dadl.yaml` when present, otherwise
  `examples/issue-tracker/dadl.yaml`; `--model` overrides and invalid models print
  diagnostics and exit `1`.
- Database URL comes from `--database-url`, else `DADL_DATABASE_URL`, else
  `postgres://postgres:postgres@localhost:55432/dadl_test`. If connecting fails and
  `compose.yaml` exists (and `--no-docker` is not set), `dadl dev` runs
  `docker compose up -d --wait` and retries.
- `--ui web|studio|api` selects the static UI (default `web`); when its dist
  `index.html` is missing and `--no-build` is not set, it runs
  `pnpm --dir apps/<web-runtime|studio> build`. `--web-dir` serves an explicit build.
- When the model declares `permissions` (and `--no-seed` is not set), it seeds/reuses
  a role (`--seed-role`, default `admin`) and actor user (`--seed-name` default
  `Demo Admin`, `--seed-email` default `demo@example.com`) via transactional storage
  inserts, filling required string/email/enum fields and honoring defaults.
- Prints `Model`, `Database`, `URL`, and seeded `Actor role`/`Actor UUID`/`Actor URL`
  (`http://<bind>/?actor=<uuid>`). Bind addresses starting `0.0.0.0` print as
  `127.0.0.1`.
- `--no-docker` and `--no-seed` disable automatic compose/seeding.

## `dadl token` — bearer token issuing

Issue a signed runtime bearer token for an actor UUID:

```bash
cargo run -p dadl-cli -- token --actor 33333333-3333-3333-3333-333333333333 \
  --secret my-secret --ttl-seconds 3600
# or with DADL_AUTH_SECRET set:
cargo run -p dadl-cli -- token --actor <uuid>
```

Prints `dadl1.<base64url(payload)>.<base64url(hmac-sha256)>`. Default TTL is 3600
seconds; `--ttl-seconds 0` issues an immediately expired token. Errors (invalid actor
UUID, missing secret) exit `1`. Use with `dadl-runtime --token-secret <secret>` and
`Authorization: Bearer <token>` (see `docs/runtime.md`).

## `dadl inspect` — model inspector

Print a structural summary of a valid model:

```bash
cargo run -p dadl-cli -- inspect examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- inspect examples/issue-tracker/dadl.yaml --format json
```

Human output includes application metadata, entity/field counts, each entity's fields
with types/constraints/computed expressions, permissions policies, workflow
transitions and actions, and views pages/navigation. JSON output serializes the
`InspectReport`:

```json
{
  "application_id": "issue-tracker",
  "application_name": "Issue Tracker",
  "entity_count": 5,
  "field_count": 23,
  "computed_field_count": 6,
  "entities": [{"name": "issue", "id": "entity:issue", "fields": []}],
  "permissions": {"user_entity": "user", "role_field": "role", "role_name_field": "name", "policies": {}},
  "workflows": [{"entity": "issue", "field": "status", "initial": "open", "transitions": []}],
  "views": {"default": "issue_list", "navigation": [], "pages": []}
}
```

Invalid models print the same diagnostics as `dadl check` and exit `1`.

## `dadl graph` — dependency graph viewer

Show computed-field dependencies and evaluation order per entity:

```bash
cargo run -p dadl-cli -- graph examples/computed-fields/dadl.yaml
cargo run -p dadl-cli -- graph examples/computed-fields/dadl.yaml --format json
cargo run -p dadl-cli -- graph examples/computed-fields/dadl.yaml --format mermaid
```

Human output example:

```text
Entity order:
  evaluation order: greeting, subtotal, doubled
  - doubled = subtotal * 2
    dependencies: subtotal
    external inputs: none
  - subtotal = price * quantity
    dependencies: none
    external inputs: price, quantity
```

JSON serializes `GraphReport { entities: [{ entity, evaluation_order, nodes: [{ field,
expression, dependencies, external_inputs }] }] }`. Mermaid emits a
`flowchart LR` diagram with computed dependency edges (`dependency --> dependent`).
Models without computed fields print `No computed fields.` / empty entities.

## `dadl eval` — expression debugger

Compile and evaluate an expression in an entity's type environment with JSON context:

```bash
cargo run -p dadl-cli -- eval examples/computed-fields/dadl.yaml \
  --entity order \
  --expression "subtotal * 2" \
  --context '{"price":"10.5","quantity":2}'

cargo run -p dadl-cli -- eval examples/issue-tracker/dadl.yaml \
  --entity issue \
  --expression 'coalesce(assignee.name, "Unassigned")' \
  --context '{"title":"Fix","status":"open","assignee":null}' \
  --format json
```

Behavior:

- Context is a JSON object keyed by entity field names; unknown keys or wrong JSON
  types produce `DADL_INVALID_CONTEXT`.
- Missing stored fields default to null; missing reference fields default to a
  null-shaped object so nested paths/`coalesce` work; reference context values accept
  objects or null.
- Context values are converted by model type (integer, decimal string/number,
  boolean, date/datetime/string).
- Computed fields referenced by the expression are evaluated automatically in
  dependency order from the stored-field context unless explicitly supplied in the
  context; unrelated computed fields are not evaluated.
- JSON success output: `{ "valid": true, "entity", "expression", "type",
  "references", "value" }`; human output prints `type`, `references`, and `result`.
- Failures exit `1` with human error on stderr or JSON
  `{ "valid": false, "error": { "code", "message" } }` on stdout using codes
  `DADL_UNKNOWN_ENTITY`, `DADL_INVALID_CONTEXT`, `DADL_INVALID_EXPRESSION`, and
  `DADL_EVAL_ERROR` (invalid models print normal diagnostics).

## `dadl plugin` — external plugin scaffolding

Create an external WASM plugin package and rebuild its artifact after editing
`plugin.wat`:

```bash
cargo run -p dadl-cli -- plugin init my-plugin --id @acme/my-plugin
cargo run -p dadl-cli -- plugin build my-plugin
```

`plugin init` writes `manifest.json`, `plugin.wat`, compiled `plugin.wasm`,
`model.yaml`, and `README.md`; it refuses to overwrite existing files. `plugin build`
compiles `plugin.wat`, writes the manifest `entry` artifact, and refreshes the SHA-256
`integrity` field. Run the generated plugin with `--plugin-dir my-plugin`; see
`docs/plugin-authoring.md` for the manifest/WASM ABI, permissions, limits, and
troubleshooting.

## `dadl migrate` — schema migration preview/apply

Plan and apply PostgreSQL schema migrations outside server startup:

```bash
# preview only (no schema/migration writes)
cargo run -p dadl-cli -- migrate examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --dry-run --format json

# apply, supplying a required-field backfill value
cargo run -p dadl-cli -- migrate model.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --backfill note.status=active --format json

# opt in to destructive drops
cargo run -p dadl-cli -- migrate model.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --allow-destructive
```

Flags include `--app-id` (default model `application.id`), `--dry-run`,
`--allow-destructive`, repeatable `--backfill entity.field=value` (boolean/integer/
quoted-string/bare-string scalars), `--format human|json`, and the shared
`--database-*` pool/TLS options. Identical active content (ignoring version) succeeds
as an up-to-date no-op; changed models bump target version (`active.version + 1`) and
apply via `SchemaPlanner::plan_with_backfills`. Connection/plan/apply errors exit `1`
with JSON error `{valid:false,error:{code:"DADL_MIGRATION_ERROR",message}}` or human
error. Studio also exposes interactive migration preview/apply through the local dev
API (`docs/studio.md`), backed by the same planner/apply path against the running
runtime's storage/app schema.

## `dadl init` — project templates

Create a new project directory with a valid `dadl.yaml`:

```bash
cargo run -p dadl-cli -- init my-app
cargo run -p dadl-cli -- init my-issue-tracker --template issue-tracker
```

Templates:

- `blank` (default): minimal `my-app` model with a `note` entity (`title`, `done`).
- `issue-tracker`: full Issue Tracker example with role/user/project/issue/comment
  entities, computed fields, permissions, workflows, and 13 view pages.

`dadl init` creates the directory when absent, writes `dadl.yaml`, prints
`Created <path> (template: <name>)`, and refuses to overwrite an existing
`dadl.yaml` (exit `1`; existing file untouched). Filesystem errors exit `1`; invalid
CLI usage/template names exit `2`.

## Developer workflow and hot reload

```bash
cargo run -p dadl-cli -- init demo --template issue-tracker
cargo run -p dadl-cli -- check demo/dadl.yaml
cargo run -p dadl-cli -- inspect demo/dadl.yaml
cargo run -p dadl-cli -- graph demo/dadl.yaml --format mermaid
cargo run -p dadl-cli -- eval demo/dadl.yaml --entity issue \
  --expression 'concat(title, " [", coalesce(status, "open"), "]")' \
  --context '{"title":"Demo","status":"open"}'
```

Frontend applications use Vite dev servers with hot module reload:

```bash
pnpm --dir apps/web-runtime dev
pnpm --dir apps/studio dev
```

Vite proxies `/api` and `/health` to the Rust runtime on `http://127.0.0.1:3000`.
Production builds are served same-origin through `dadl-runtime --web-dir <dist>`
(see `docs/web-runtime.md`).

DADL Studio (`apps/studio`) builds on these CLI/library capabilities through the
local runtime dev API (`/api/dev/check`, `/graph`, `/eval`, `/templates`) and provides
a browser editor with live diagnostics, model inspector, dependency graph viewer, and
expression debugger. See `docs/studio.md` for usage and dev endpoint shapes.

## Library API

`dadl-devtools` exposes:

- `inspect_model(&ApplicationModel) -> InspectReport`
- `dependency_graph(&ApplicationModel) -> Result<GraphReport, ToolError>`
- `evaluate_expression(&ApplicationModel, entity, expression, &serde_json::Value) ->
  Result<EvalReport, ToolError>`
- `TEMPLATES`, `template_by_name(name)` (embedded root `templates/*/dadl.yaml`)

The analyzer exposes `entity_type_environment(model, entity)` for building the same
cycle-guarded expression type environment used by computed-field validation and
debugging.
