# DADL

DADL (Declarative Application Definition Language) is a declarative language and
platform for describing, validating, and executing applications from one model.

The repository currently implements the language toolchain (parsing restricted
YAML/JSON, a typed normalized Application Model, static semantic validation, computed
fields, and the `dadl check` CLI), the Data Engine with in-memory and PostgreSQL
adapters, the HTTP Runtime API (`dadl-runtime`) with declarative role-based
permissions (role-based plus record where conditions pushed into storage queries and field allowlists), state-machine workflows (transition roles, guards, `set` actions, and durable audit history), computed-field query filters/sorts pushed into storage, and UI view definitions, and the React web
runtime (`apps/web-runtime`) rendering tables, forms, cards, navigation, filters,
actions, and conditional elements over the Issue Tracker vertical slice (role, user,
project, issue, comment). The DADL website (`apps/website`) provides an interactive
particle-wordmark landing page and a bilingual browser for `docs/en-US/` and
`docs/ru-RU/`.

## How DADL works

```mermaid
flowchart TD
    MODEL(["<code>dadl.yaml</code> / <code>dadl.json</code><br/>Declarative application model"])

    subgraph LANG["Language toolchain"]
        direction LR
        PARSER["parser<br/><code>dadl-parser</code>"]
        ANALYZER["analyzer<br/><code>dadl-analyzer</code>"]
        EXPR["expressions<br/><code>dadl-expressions</code>"]
        DEPS["dependencies<br/><code>dadl-dependencies</code>"]
        APPMODEL[("Normalized<br/><code>ApplicationModel</code><br/>entities + permissions + workflows + views")]
        CLI["<code>dadl check</code> CLI"]
        PARSER --> ANALYZER
        EXPR --> ANALYZER
        DEPS --> ANALYZER
        ANALYZER --> APPMODEL
        ANALYZER --> CLI
    end

    MODEL --> PARSER

    subgraph RUNTIME["Runtime startup - <code>dadl-runtime</code>"]
        direction TB
        LOAD["Load and analyze model"]
        COMPARE{"Same content as<br/>active model?"}
        PLAN["SchemaPlanner<br/>classify changes + backfills"]
        APPLY["Apply schema plan<br/>transaction + migration history"]
        SKIP["Reuse active model"]
        COMPUTED["Compile computed fields<br/>+ dependency graph"]
        LOAD --> COMPARE
        COMPARE -->|"no / new"| PLAN
        PLAN --> APPLY
        COMPARE -->|"yes"| SKIP
        APPLY --> COMPUTED
        SKIP --> COMPUTED
    end

    APPMODEL --> LOAD

    subgraph DATA["Data Engine - <code>StoragePort</code>"]
        direction LR
        PORT["Logical CRUD / queries<br/>transactions / schema plans"]
        MEMORY["In-memory adapter<br/><code>InMemoryStorage</code>"]
        POSTGRES["PostgreSQL adapter<br/><code>PostgresStorage</code>"]
        PORT --> MEMORY
        PORT --> POSTGRES
    end

    APPLY --> PORT
    COMPUTED --> API

    subgraph API["HTTP API - <code>axum</code>"]
        direction TB
        AUTH["Role-based permissions<br/><code>X-DADL-Actor</code> policy checks"]
        ENDPOINTS["<code>/health</code> - <code>/api/model</code><br/>CRUD - list - typed query<br/>workflow transitions + actions"]
        EVAL["Evaluate computed fields on reads<br/>chains + nested references"]
        ERR["Typed JSON errors<br/>stable status mapping"]
        AUTH --> ENDPOINTS
        ENDPOINTS --> EVAL
        ENDPOINTS --> ERR
    end

    CLIENT(["Browser"]) --> UI["React Web Runtime<br/><code>apps/web-runtime</code><br/>navigation - tables - forms - cards - filters - actions - conditions"]
    CLIENT --> STUDIO["DADL Studio<br/><code>apps/studio</code><br/>editor - diagnostics - inspector - graph - expression debugger"]
    UI -->|"/api/model + entities<br/><code>X-DADL-Actor</code>"| AUTH
    STUDIO -->|"/api/dev/check - graph - eval - templates"| ENDPOINTS
    ENDPOINTS -->|"read / write"| PORT
    POSTGRES --> POSTGRES_DB[("PostgreSQL<br/><code>_dadl</code> metadata + app schema")]

    classDef model fill:#f3eefc,stroke:#7a5ac8,color:#1c2b3a
    classDef toolchain fill:#eef6ff,stroke:#4a7fc1,color:#1c2b3a
    classDef runtime fill:#eefbf3,stroke:#3d9a67,color:#1c2b3a
    classDef data fill:#fff4e5,stroke:#c98428,color:#1c2b3a
    classDef api fill:#fceef2,stroke:#b5567a,color:#1c2b3a

    class MODEL,APPMODEL,POSTGRES_DB model
    class PARSER,ANALYZER,EXPR,DEPS,CLI toolchain
    class LOAD,COMPARE,PLAN,APPLY,SKIP,COMPUTED runtime
    class PORT,MEMORY,POSTGRES data
    class AUTH,ENDPOINTS,EVAL,ERR,CLIENT,UI,STUDIO api
```

A single DADL model is validated by the language toolchain, synchronized into storage
by the runtime schema planner, and served through the HTTP API. Reads return stored
`fields` plus evaluated `computed` values; writes and queries go through the same
`StoragePort` contract for in-memory or PostgreSQL storage.

High-level concept and roadmap: [`docs/en-US/concept.md`](docs/en-US/concept.md).

## Requirements

- Rust toolchain (`cargo`, `rustc`) for building and testing the workspace.
- Node.js + pnpm for the web runtime, Studio, and repository SDD tooling (OpenSpec is
  invoked through pinned `npx`; SDD scripts run directly on Node.js).
- PostgreSQL (or Docker with Compose for the automatic `dadl dev` database).

## Quick start: one command demo

Install frontend dependencies once, then start the Issue Tracker demo:

```bash
pnpm install
cargo run -p dadl-cli -- dev --bind 127.0.0.1:3100
```

`dadl dev` loads `examples/issue-tracker/dadl.yaml` (or `./dadl.yaml`), starts
PostgreSQL via `docker compose up -d --wait` when the database is unreachable and
`compose.yaml` is present, builds the selected UI (`apps/web-runtime/dist`) when
missing, appends/seeds a reusable demo `admin` actor, and serves API + UI on one port.
It prints the ready URL, actor UUID and clickable `?actor=<uuid>` URL.

Common options:

```bash
cargo run -p dadl-cli -- dev --ui studio --bind 127.0.0.1:3101   # DADL Studio
cargo run -p dadl-cli -- dev --ui api --no-build                  # API only
cargo run -p dadl-cli -- dev --model my-app/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test
cargo run -p dadl-cli -- dev --no-docker --no-seed               # use existing DB, no seed
cargo run -p dadl-cli -- dev --seed-role member --seed-name Bob \
  --seed-email bob@example.com
```

If port `3000` (the default bind) is busy, pass another `--bind` port such as
`127.0.0.1:3100`.

### Production runtime flags

`dadl-runtime` exposes production hardening options:

```bash
# signed bearer-token auth instead of X-DADL-Actor
cargo run -p dadl-cli -- token --actor <user-uuid> --secret "$env:DADL_AUTH_SECRET"
cargo run -p dadl-runtime -- --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 --token-secret "$env:DADL_AUTH_SECRET" \
  --cors-origin http://localhost:5174 --rate-limit-rps 20

# Studio manual runtime needs --dev-endpoints (dadl dev enables it automatically)
cargo run -p dadl-runtime -- --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3001 --dev-endpoints --web-dir apps/studio/dist
```

`/api/dev/*` endpoints are disabled by default; CORS allowlist and global rate limit
(`429 RATE_LIMITED`) are opt-in (`docs/en-US/runtime.md`).

PostgreSQL pool/TLS/reconnect options are shared by `dadl-runtime` and `dadl dev`:

```bash
# flags override matching DADL_DATABASE_* environment variables
cargo run -p dadl-runtime -- --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --database-pool-size 16 --database-connect-timeout-seconds 10 \
  --database-connect-retries 3 --database-tls-mode verify-full \
  --database-ca-cert ./certs/postgres-ca.pem

# env-only example
$env:DADL_DATABASE_TLS_MODE = "require"
$env:DADL_DATABASE_POOL_SIZE = "8"
```

Supported env variables: `DADL_DATABASE_POOL_SIZE`,
`DADL_DATABASE_CONNECT_TIMEOUT_SECONDS`, `DADL_DATABASE_CONNECT_RETRIES`,
`DADL_DATABASE_TLS_MODE` (`disable` default, `require`, `verify-full`), and
`DADL_DATABASE_CA_CERT` (PEM, `verify-full` only). Invalid values fail startup before
binding or starting Compose; TLS never falls back to plaintext. Pooled connections
reconnect automatically after PostgreSQL drops them (`docs/en-US/runtime.md`,
`docs/en-US/data-engine.md`).

## Usage

```bash
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.json
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --print-model
cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml --format json
cargo run -p dadl-cli -- inspect examples/issue-tracker/dadl.yaml
cargo run -p dadl-cli -- graph examples/computed-fields/dadl.yaml --format mermaid
cargo run -p dadl-cli -- eval examples/computed-fields/dadl.yaml \
  --entity order --expression "subtotal * 2" \
  --context '{"price":"10.5","quantity":2}' --format json
cargo run -p dadl-cli -- init my-app --template issue-tracker
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --format json
cargo run -p dadl-cli -- build my-site/dadl.yaml --out dist   # site plugin model
```

Run the HTTP Runtime API against PostgreSQL:

```bash
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000
```

Build and serve the React web runtime same-origin with the API:

```bash
pnpm install
pnpm --dir apps/web-runtime build
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 \
  --web-dir apps/web-runtime/dist
```

Run DADL Studio (editor, inspector, dependency graph viewer, expression debugger):

```bash
pnpm --dir apps/studio dev      # http://127.0.0.1:5174, proxies /api to :3000
pnpm --dir apps/studio build    # dist servable with --web-dir apps/studio/dist
pnpm --dir apps/studio test
```

Run the DADL website (interactive particle-wordmark landing page and bundled
documentation browser):

```bash
pnpm website:dev                # http://127.0.0.1:5175, landing at /, docs at /docs
pnpm website:test
pnpm website:parity             # build static DADL website and compare DOM/docs/CSS parity
pnpm website:build              # dist servable with --web-dir apps/website/dist
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 \
  --web-dir apps/website/dist
```

The website renders the English docs (`docs/en-US/README.md` + `docs/en-US/*.md`) at
`/docs` and `/docs/:slug`, and the Russian mirror (`docs/ru-RU/README.md` +
`docs/ru-RU/*.md`) at `/docs/ru-RU` and `/docs/ru-RU/:slug`. Both locales share the
same slugs and grouped
sidebar sections (`Getting started`, `Guide`, `Platform`, `Roadmap` / localized
titles), a language switch (`EN-US` / `RU-RU`) preserving the current page, per-page
headings/TOC, client-side routing for relative Markdown links inside the active locale,
locale-scoped client-side search across titles/headings/body text, callout styling, and
lazy-rendered Mermaid diagrams (source text remains as fallback if rendering fails).
On phones the docs use a compact single-row topbar with a localized `Menu`/`Меню`
toggle that opens the grouped sidebar as a drawer; the article is visible immediately
and Escape, the toggle, or navigation closes the drawer.
Each route updates localized title/description/canonical/Open Graph/Twitter metadata in
the browser, and `pnpm website:build` emits baked static route copies under
`dist/docs/{,ru-RU}/index.html` and `dist/docs/{,ru-RU}/<slug>/index.html` for crawlers
and social previews; set `DADL_SITE_URL` (for example `https://example.com`) at build
time to make canonical and `og:url` values absolute.

Build and serve the declarative website model instead:

```bash
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out examples/website/dist
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000 \
  --web-dir examples/website/dist
```

The generated directory includes landing `index.html`, English docs under `docs/`
(`docs/index.html` from `docs/en-US/README.md` plus every `docs/en-US/*.md` slug) and
Russian docs under `docs/ru-RU/` (via `source_root: ../..`), grouped sidebar navigation,
language switch links, docs CSS + client search/Mermaid script (`docs/docs.css`,
`docs/docs.js`), wordmark CSS/JS, site CSS/script, and `404.html` (served with HTTP 404
by `--web-dir` for unknown routes). Optional `site.base_path: /dadl` or
`dadl build --base-path /dadl` prefixes root-relative links/assets/head/component/docs
URLs for subpath hosting while keeping output file paths unchanged (CLI override wins).
`pnpm website:parity` builds this model to a temporary directory and compares every
English and Russian docs page (localized titles/grouped sidebar/language switch/TOC/
headings/links/metadata) plus landing semantic DOM, head tags, and key CSS tokens/
declarations against `apps/website` and the prototype styles.

Build the static declarative website into `dist-site/` (ignored build output):

```bash
pnpm website:build:dadl
```

CI (`.github/workflows/ci.yml`) runs Rust fmt/clippy/tests with a PostgreSQL 16
service, frontend tests/builds + `website:parity`, and uploads the generated
`dist-site` artifact. `.github/workflows/website-pages.yml` runs
`actions/configure-pages@v5` first, passes its `base_path` output to
`cargo run -p dadl-cli -- build ... --base-path`, and deploys the static site to GitHub
Pages on `main` for public repositories or on manual dispatch (private repositories
without a Pages-capable plan are skipped automatically). With the effective base path,
project Pages subpaths such as `/dadl/` work without requiring a custom domain.

Create and run a new external WebAssembly plugin scaffold:

```bash
cargo run -p dadl-cli -- plugin init my-plugin --id @acme/my-plugin
cargo run -p dadl-cli -- check my-plugin/model.yaml --plugin-dir my-plugin
cargo run -p dadl-cli -- build my-plugin/model.yaml --out my-plugin/dist --plugin-dir my-plugin
cargo run -p dadl-cli -- plugin build my-plugin
```

See [`docs/en-US/plugin-authoring.md`](docs/en-US/plugin-authoring.md) for the complete authoring
guide.

Invalid examples live under `examples/invalid/`.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Documentation is part of SDD implementation: `plan.md` records the documentation
impact (or `None.`), `tasks.md` lists required updates in its `Documentation` section,
and `verify.md` cannot become `CURRENT` while any such task remains open.

PostgreSQL adapter integration tests run against a real database when
`DADL_TEST_DATABASE_URL` is set (they skip gracefully when it is unset):

```powershell
$env:DADL_TEST_DATABASE_URL = "postgres://postgres:postgres@localhost:55432/dadl_test"
cargo test -p dadl-data-postgres
```

SDD checks:

```bash
node scripts/sdd-state.mjs check
node scripts/check-change-size.mjs
node scripts/backlog.mjs check
node --test scripts/backlog.test.mjs
cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --frozen
cargo run -p dadl-cli -- plugins --model examples/website/dadl.yaml --frozen
npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive
```

Plugin lockfiles: `dadl.lock` beside a model pins resolved plugins, platform/ABI/manifest
schema versions, dependency constraints, config, permissions, and artifact integrity.
Generate/update with `dadl plugins --model <model> --write-lock`; `--frozen`/`--check-lock`
verifies without writing; `dadl check`/`build`/`dev` and runtime `load_model` verify a
sibling lockfile automatically when present.

Centralized backlog: edit `docs/backlog.json` (single canonical source with `en`/`ru`
text and statuses/dependencies), then run `node scripts/backlog.mjs render` (or
`pnpm backlog:render`) to regenerate `docs/en-US/roadmap.md` and
`docs/ru-RU/roadmap.md`. `node scripts/backlog.mjs check` fails on invalid items or
stale generated roadmap pages and runs in CI.

## Documentation

- [`docs/en-US/`](docs/en-US/) - English documentation bundle (`README.md` overview +
  language/runtime/data-engine/plugin/site/studio docs with the same slugs as the
  Russian mirror).
- [`docs/en-US/language.md`](docs/en-US/language.md) — MVP language reference and restricted
  YAML/JSON profile.
- [`docs/en-US/data-engine.md`](docs/en-US/data-engine.md) — Data Engine storage-port contract,
  hybrid relational mapping, system schema, migrations, and computed-field policy.
- [`docs/en-US/expressions.md`](docs/en-US/expressions.md) — typed expression engine syntax,
  semantics, errors, and built-in functions.
- [`docs/en-US/dependencies.md`](docs/en-US/dependencies.md) — dependency graph, cycles,
  topological evaluation, and incremental recomputation.
- [`docs/en-US/diagnostics.md`](docs/en-US/diagnostics.md) — diagnostic shape, codes, and CLI
  contract.
- [`docs/en-US/concept.md`](docs/en-US/concept.md) — preliminary platform concept and long-term
  plan.
- [`docs/en-US/runtime.md`](docs/en-US/runtime.md) - Runtime HTTP API, schema synchronization,
  computed-field evaluation, error mapping, and Issue Tracker walkthrough.
- [`docs/en-US/web-runtime.md`](docs/en-US/web-runtime.md) - React web runtime setup, static
  hosting, actor/permissions UI flow, and Issue Tracker walkthrough.
- [`docs/en-US/devtools.md`](docs/en-US/devtools.md) - CLI developer tools: model inspection,
  dependency graphs, expression debugger, templates, and dev workflow.
- [`docs/en-US/studio.md`](docs/en-US/studio.md) - DADL Studio editor, runtime dev API,
  dependency graph viewer, expression debugger, and dev/static hosting.
- [`apps/website/`](apps/website/) - Landing page and bilingual bundled documentation
  browser (`/docs`, `/docs/ru-RU`); `pnpm website:dev`, `website:test`, and
  `website:build`.
- [`docs/en-US/plugins.md`](docs/en-US/plugins.md) - Plugin-first kernel architecture (bare
  `dadl-kernel`, `crates/dadl-standard-plugins`, capability gating,
  `plugins: ["@dadl/preset-app"]`, section/component hooks, `dadl plugins`, external
  `--plugin-dir` manifests/permissions/integrity, sandboxed WASM plugin ABI/limits) and
  extension model.
- [`docs/en-US/plugin-authoring.md`](docs/en-US/plugin-authoring.md) - Plugin author guide:
  `dadl plugin init`/`build` scaffolding, manifest/permissions/integrity, WASM ABI and
  host imports, in-repo Rust plugins, diagnostics/troubleshooting.
- [`docs/en-US/site.md`](docs/en-US/site.md) - HTML/site plugin (`@dadl/preset-site`) `site`
  schema and static `dadl build` output.
- [`docs/en-US/docs-plugin.md`](docs/en-US/docs-plugin.md) - Markdown docs plugin
  (`@dadl/plugin-docs`): legacy and localized `locales` collections, grouped
  navigation, language switch, front matter/callouts/Mermaid/search, sidebar/TOC/link
  routing, merged build output.
- [`docs/ru-RU/`](docs/ru-RU/) - Russian translations mirroring the bundled docs and
  `README.md` with the same slugs for the bilingual website/model.
- [`docs/en-US/wordmark-plugin.md`](docs/en-US/wordmark-plugin.md) - particle wordmark plugin
  (`@dadl/plugin-particle-wordmark`), component props/assets, and
  `examples/website/dadl.yaml` declarative landing/docs model.
- [`docs/backlog.json`](docs/backlog.json) - canonical centralized backlog (localized
  snapshot, sections, items, statuses, priorities, dependencies, next step); edit it
  and run `node scripts/backlog.mjs render`.
- [`docs/en-US/roadmap.md`](docs/en-US/roadmap.md) - generated English roadmap/backlog
  page (Russian mirror generated at `docs/ru-RU/roadmap.md`).
- [`openspec/`](openspec/) — SDD specs, changes, and the `sdd-loop` schema.
