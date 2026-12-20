---
navTitle: "Roadmap"
---

# Roadmap and Remaining Tasks

<!-- Generated from docs/backlog.json by scripts/backlog.mjs. Do not edit directly. -->

Status snapshot after completing the data/query/schema follow-ups, runtime/security
hardening (TLS, shared rate limiting, OIDC login redirect, policy metrics, coordinated
audit pruning), Studio migration UI, Studio multi-file workspace/save/autocomplete/
breakpoint debugger (X-01), web runtime themes/custom components/nested
layouts/permission hints (X-03), website docs experience (search, Mermaid, route
metadata), bilingual English/Russian structured docs portal with grouped
navigation/language switch in the docs plugin and website, static site/docs
`base_path`/`--base-path` subpath hosting for GitHub project Pages, centralized
canonical backlog in `docs/backlog.json`, plugin version contracts/ABI/dependency
constraints (P-09), and persisted plugin lockfiles with frozen verification (P-10).
Remaining backlog is the larger platform item P-04 (external JS/TS UI plugin host /
process plugins / physical plugin crate split), X-01 follow-ups X-06 (cross-file
imports), X-07 (stdio JSON-RPC LSP server), X-08 (expression/workflow stepping
debugger), optional pixel screenshot diff (Q-02), plus optional follow-ups noted in
rows. Behavior changes still start as OpenSpec `sdd-loop` changes before
implementation.

## Backlog

### Platform / plugin architecture (P0–P1)

| ID | Status | Task | Notes / dependencies |
|---|---|---|---|
| P-01 | Done | Plugin kernel: manifest, registry, capability/slot dispatch, lifecycle, lockfile | Done in `add-plugin-kernel` (in-repo descriptors, resolution/lock, `dadl plugins`); external loading remains P-07 |
| P-02 | Done | Missing-capability diagnostics and bare-kernel `dadl check` behavior | Done in `add-plugin-kernel` (`DADL_MISSING_CAPABILITY`, bare envelope valid) |
| P-03 | Done | Extract standard plugins + explicit presets (`preset-app`, `preset-site`) | Complete: standard manifests/preset in `dadl-standard-plugins` (kernel empty); application model analysis moved into plugin `compile_section`/`validate_model` hooks (`move-standard-analysis-into-plugins`); full standard catalog incl. storage-memory/postgres, runtime-http, web-runtime providers, model plugin snapshot/lock, and runtime capability gating (`complete-standard-plugin-catalog`) |
| P-04 | In progress | Frontend/site plugin host (Node/Vite ESM plugins, components, assets, HTML/CSS/JS primitives) | Static HTML/site plugin foundation done in `add-site-html-plugin` (`dadl-plugin-site`, `dadl build`, plugin section hooks); component/Node/Vite plugin host remains |
| P-05 | Done | Docs plugin (Markdown collections/layout/routes/link rewriting) | Done in `add-docs-plugin` (`@dadl/plugin-docs`, static docs pages/sidebar/TOC/link routing, merged CLI build report) |
| P-06 | Done | Particle-wordmark plugin + DADL landing example + parity tests | Done in `add-wordmark-landing` + `add-static-site-hosting` + `add-website-docs-bundle` + `add-website-parity-harness` (`@dadl/plugin-particle-wordmark`, `examples/website/dadl.yaml` with full repository README/docs via `source_root: ../..`, `404.html` runtime 404 hosting, DOM/asset/algorithm tests, `pnpm website:parity` docs/DOM/CSS parity); optional pixel screenshot diff remains follow-up |
| P-07 | Done | External plugin loading/sandbox (WASM runtime plugins, capability permissions, integrity) | Complete: `--plugin-dir`, JSON manifests, SHA-256 integrity, fuel/memory-limited WASM validate/render hooks, permission-gated env/fs read imports, and network host import `dadl.http_get` (`network` `http:<host\|*>`, timeouts/16KiB bound, denied hosts fail before connect) via `add-external-plugin-manifests`, `add-wasm-plugin-runtime`, and `expose-wasm-network-host-import` |
| P-08 | Done | Standard plugin docs, templates, scaffolding for plugin authors | Done in `add-plugin-scaffolding` (`docs/plugin-authoring.md`, `dadl plugin init <dir> [--id]`, `dadl plugin build <dir>`, scaffold manifest/WAT/WASM/model/README + tests) |
| P-09 | Done | Plugin version contracts and ABI compatibility | Done in `add-plugin-version-contracts`: centralized `PLATFORM_VERSION`/`KERNEL_VERSION`/`HOST_ABI_VERSION`/`MANIFEST_SCHEMA_VERSION` constants and requirement helpers, required manifest `manifest_version`/`abi` validation, versioned `requires`/`includes` constraints with transitive conflict diagnostics, standard/scaffold version sourcing, and tests/docs. |
| P-10 | Done | Plugin lockfile and frozen verification | Done in `add-plugin-lockfile`: versioned `dadl.lock` JSON (platform/ABI/manifest schema, lock_hash, ordered plugin entries with dadl/abi/deps/config/permissions/entry/integrity), expanded lock hash, `dadl plugins --lockfile/--write-lock/--check-lock/--frozen`, automatic sibling lock verification in check/build/dev and runtime `load_model`, checked-in example locks, CI frozen checks, tests/docs. |

### Data Engine / PostgreSQL (P1–P2)

| ID | Status | Task | Notes / dependencies |
|---|---|---|---|
| D-01 | Done | Concurrent runtime storage sessions / remove single storage mutex bottleneck | Done in `add-storage-sessions` (`StoragePort::open_session`, PostgreSQL per-request sessions over pool; InMemory exclusive fallback) |
| D-02 | Done | Computed-field materialization design (explicit declaration, column, invalidation) | Complete: `materialized: true` declaration/validation, planner add/backfill/drop/type changes, memory + PostgreSQL physical columns, in-transaction targeted reverse-reference invalidation (nested chains, unaffected rows untouched, rollback), migration full backfill, PostgreSQL stored-column query pushdown, runtime `fields` omission, `materialized_computed_fields` capability rejection, tests/docs (`add-materialized-computed-fields`, `optimize-materialized-computed-fields`), and PostgreSQL targeted input loading without full-table snapshots during write invalidation (`avoid-postgres-materialized-snapshot`) |
| D-03 | Done | Query index/performance planning and query pushdown coverage for field-level rules | Complete: reference-column indexes (`add-reference-indexes`), computed/policy query pushdown, and field-masking query/list projection pushdown into adapter SELECTs with runtime computed-dependency roots + response masking (`push-field-masking-query-projection`); single-record reads keep full fetch + masking |
| D-04 | Done | Real TLS-enabled PostgreSQL integration test environment for `verify-full` | Complete: harness in `add-postgres-tls-test-env` (`compose.tls.yaml`, `scripts/postgres-tls.sh`, env-gated `verify_full_tls_connects_with_ca_and_rejects_untrusted`), and CI rust job wires TLS start/test/teardown (`wire-ci-e2e-tls`); default DB remains `ssl=off` and local test skips without TLS env |
| D-05 | Done | Schema migration/backfill UI + configurable destructive/backfill plans outside library startup | Done: `dadl migrate` preview/apply (`add-migrate-cli` with `--dry-run`, `--allow-destructive`, repeatable `--backfill`, pool/TLS options) and interactive Studio Schema migrations panel + `/api/dev/migrate/preview\|apply` dev endpoints with JSON backfills, destructive opt-in, no-op/plan reporting and runtime snapshot swap (`add-studio-migration-panel`) |
| D-06 | Done | Stable-identity rename execution review/coverage gaps in docs | Complete: planner/adapter rename execution, name-derived id adoption to explicit ids (`AdoptEntityId`/`AdoptFieldId`, data + `_dadl.schema_objects` preserved), PostgreSQL deterministic reference-index renaming on entity/field renames, memory/PostgreSQL tests/docs (`adopt-name-derived-ids-and-rename-indexes`) |

### Runtime / security / workflows (P1–P2)

| ID | Status | Task | Notes / dependencies |
|---|---|---|---|
| R-01 | Done | OIDC/JWKS, refresh/revocation, login UI for bearer-token auth | Complete: HMAC access/refresh tokens with jti/typ, single-use refresh rotation, static/local/storage-backed durable revocation (`_dadl.revoked_tokens` + memory), local OIDC/JWKS RS256 verification, remote OIDC discovery/JWKS fetch with TTL caching and forced refresh on rotation, issuer/audience/nbf checks, web refresh/sign-out UX, and hosted-IdP OIDC authorization-code + PKCE redirect/discovery/exchange through runtime endpoints (`add-oidc-login-redirect`) |
| R-02 | Done | Distributed/per-IP rate limiting and optional HTTP/TLS termination configuration | Complete: per-IP in-memory limiter (`add-per-ip-rate-limit`), PostgreSQL shared token-bucket limiter (`--rate-limit-shared` / `_dadl.rate_limits` / `StoragePort::take_rate_limit`) and built-in HTTPS termination (`--tls-cert`/`--tls-key` PKCS#8 + native-tls/TLS listener) in `add-runtime-tls-and-shared-limiter` |
| R-03 | Done | Workflow non-literal transition actions, audit retention/export, history UI | Complete: non-literal `set` expressions (`add-workflow-expression-actions`), CSV export (`add-workflow-audit-export`), startup + periodic pruning (`add-workflow-audit-retention-history-ui`, `schedule-audit-retention-pruning` with `--audit-retention-interval-seconds`), card History/Export CSV UI, and PostgreSQL transaction-advisory maintenance-lock coordination so replicas skip concurrent prune sweeps (`coordinate-audit-pruning`) |
| R-04 | Done | Studio/browser E2E automation and token/login UX in web runtime | Complete: token/refresh/sign-out UX, hosted IdP login redirect flow (`add-oidc-login-redirect`), and Playwright E2E in `add-web-runtime-browser-e2e` against built SPA + fixture API (refresh login, history, CSV download, sign-out); live-backend/live-IdP browser E2E remains an optional deployment check |
| R-05 | Done | Backend metrics/observability for pools, rules, queries | Complete: `GET /metrics` Prometheus text with HTTP counts/errors/duration/rate-limited/build info (`add-runtime-metrics`), labeled entity operation counters, storage pool gauges via `StoragePort::pool_stats()` (`refine-runtime-metrics`), and labeled policy decision counters (`add-policy-decision-metrics`) |

### Developer experience / frontends (P1–P2)

| ID | Status | Task | Notes / dependencies |
|---|---|---|---|
| X-01 | Done | Studio multi-file workspace, save-to-disk, LSP/autocomplete, breakpoint debugger | Complete: multi-file tabs/workspace persistence and save-to-disk handle/picker/download fallback (`add-studio-multi-file-workspace`), plus context-aware autocomplete dev endpoint/editor popup and computed-field trace/breakpoint debugger panel (`add-studio-autocomplete-and-debugger`); HTTP dev endpoints replace a separate stdio LSP transport |
| X-02 | Done | Authenticated `/api/dev/*`, runtime model watcher/hot reload | Complete: optional `--dev-token`/`DADL_DEV_TOKEN` bearer auth on disabled-by-default `/api/dev/*` (`add-dev-endpoint-auth`); `Runtime::reload_model` + file watcher (`--watch-model`, `--watch-model-interval-seconds`, `dadl dev --watch`) with schema/computed hot reload and weak-ref polling (`add-runtime-model-hot-reload`) |
| X-03 | Done | Web runtime themes/custom components/nested layouts/token UI/permission hints | Complete: theme modes/design tokens + Theme selector, reusable `views.components`, recursive nested `sections` layouts (`add-view-themes-components-layouts`), and runtime `/api/auth/me` identity + advisory role/action permission hints with disabled actions/summaries (`add-runtime-identity-permission-hints`) |
| X-04 | Done | Website SSR/SEO/OG/social previews, docs search, Mermaid diagram rendering | Implemented in `enhance-website-docs-experience`: per-route title/description/canonical/Open Graph/Twitter metadata in SPA, build-emitted static route HTML with baked metadata (`dist/docs/**`), client-side docs search with excerpts/navigation, and lazy Mermaid rendering with dark theme/fallback source; bilingual grouped docs, localized search/Mermaid/metadata and language switch added to both docs plugin and website in `add-bilingual-structured-docs`; full article HTML SSR remains an optional follow-up |
| X-05 | Done | Deployment/CI for website (GitHub Pages/static host) and browser E2E suite | Complete: CI/static deploy in `add-website-ci`, web runtime Playwright E2E in `add-web-runtime-browser-e2e`, and CI web job installs Playwright Chromium + runs E2E (`wire-ci-e2e-tls`) alongside Rust/PostgreSQL/TLS/website parity/artifact jobs |
| X-06 | Planned | Cross-file model imports and workspace composition | Planned: workspace/import manifest or `imports` syntax, deterministic merge semantics for entities/permissions/workflows/views/plugins, path/workspace-boundary/cycle/duplicate diagnostics, and CLI/runtime/Studio multi-file loading |
| X-07 | Planned | CLI stdio JSON-RPC LSP server | Planned: `dadl lsp` over stdio with Content-Length framing, initialize/capabilities, didOpen/didChange/didClose diagnostics, and completion via `dadl-devtools::complete_model`; hover/definition/code actions later |
| X-08 | Planned | Expression/workflow stepping debugger | Planned: expression/guard source spans, stateful debug sessions (`start`/`step`/`continue`/`variables`/`stop`), and workflow guard/transition simulation; current Studio breakpoints only step computed fields from trace |

### Documentation / verification follow-ups (P2)

| ID | Status | Task | Notes / dependencies |
|---|---|---|---|
| Q-01 | Done | Keep roadmap/plugin docs linked from README and website docs browser | This file + `docs/plugins.md` |
| Q-02 | Done | Add visual regression/parity harness for landing once plugin-built | Done via `pnpm website:parity` DOM/docs/CSS parity harness (`add-website-parity-harness`), extended to bilingual docs parity in `add-bilingual-structured-docs` (search/Mermaid/callouts/language switch/metadata); optional pixel screenshot diff remains |

## Recommended next step

All P-01?P-03/P-05?P-10, D-01?D-06, R-01?R-05, and X-01?X-05 items are implemented,
including plugin version contracts/ABI dependency constraints, persisted dadl.lock
generation/frozen/auto verification, name-derived schema adoption, query projection
pushdown, targeted Postgres materialized evaluation, Studio schema migrations, Studio
multi-file workspace/save/autocomplete/breakpoint debugger, web runtime themes/custom
components/nested layouts/permission hints, hosted OIDC redirect/exchange, website
metadata/search/Mermaid, bilingual docs portal, base-path subpath hosting, centralized
backlog generation, and policy metrics. Remaining larger item is P-04 (external JS/TS
UI plugin host/process plugins/physical runtime plugin crate split), followed by the
bounded X-01 follow-ups X-06 cross-file imports, X-07 stdio JSON-RPC LSP server, and
X-08 expression/workflow stepping debugger, plus optional Q-02 pixel screenshot diff.
The landing model remains the acceptance test for plugin boundaries: if it cannot
describe the current site without kernel special cases, the plugin boundaries are
wrong.
