---
navTitle: "Plugin architecture"
---

# Plugin Architecture

Status: kernel + standard plugin package + HTML/site/docs/wordmark plugin foundation,
declarative landing example, external manifests/integrity, sandboxed WASM plugin host,
and plugin author scaffolding/authoring guide implemented (`add-plugin-kernel`,
`extract-standard-plugins`, `add-site-html-plugin`, `add-docs-plugin`,
`add-wordmark-landing`, `add-external-plugin-manifests`, `add-wasm-plugin-runtime`,
`add-plugin-scaffolding`); external JS/TS UI plugin loading and process plugins remain
follow-ups. Start authoring with [`plugin-authoring.md`](plugin-authoring.md).

DADL should grow into a **plugin-first kernel**: the core knows how to load a
document, resolve plugins, validate plugin contributions, and host a build/runtime.
Application features are contributed by plugins. A bare kernel without plugins cannot
run an entity, expose HTTP, render a page, or store data.

## Kernel boundary

The kernel owns only:

- generic restricted YAML/JSON document loading and diagnostics;
- the top-level envelope (`version`, `application`, `plugins`);
- plugin manifest/registry loading, version/capability resolution, lifecycle ordering,
  and a lockfile/hash;
- extension-point registration and validation dispatch;
- build/runtime host execution and deterministic diagnostics.

The kernel does **not** own entities, fields, storage, HTTP, UI, permissions,
workflows, docs rendering, or a component library. Those live in standard plugins that
models opt into (directly or through a named preset).

A plugin-using model starts with an explicit manifest:

```yaml
version: 1
application:
  id: dadl-site
  name: DADL Website
plugins:
  - id: "@dadl/plugin-site"
  - id: "@dadl/plugin-html"
  - id: "@dadl/plugin-docs"
  - id: "@dadl/plugin-particle-wordmark"
site:
  # section contributed and validated by @dadl/plugin-site
```

A preset is only a convenience bundle of explicit plugins, for example
`@dadl/preset-app` (language/data/storage/runtime/Web views) or `@dadl/preset-site`
(site/HTML/docs/static build). The expansion is recorded in diagnostics/lock output so
nothing is implicitly available.

Implemented kernel slice (`crates/dadl-kernel`, `crates/dadl-standard-plugins`,
`dadl plugins` CLI):

- manifests: id, semver version, `manifest_version` (schema `1`), `dadl` platform/kernel
  compatibility requirement, `abi` host ABI requirement (`^1.0`), description, capability
  sections/components/commands, `includes` (presets), `requires` (dependencies) with
  optional semver constraints (`{id, version}` or legacy string id). Platform/kernel/ABI
  versions and requirement helpers are single-sourced from the kernel crate/workspace
  version, and standard manifests use them instead of duplicated literals;
- bare kernel (`dadl-kernel`) ships an empty registry and resolves only explicitly
  registered manifests; standard descriptors live in `dadl-standard-plugins`
  (`standard_manifests()`, `standard_registry()`), used by analyzer/CLI:
  `@dadl/plugin-data-core` (`entities`), `@dadl/plugin-permissions` (`permissions`),
  `@dadl/plugin-workflows` (`workflows`), `@dadl/plugin-views` (`views`), and
  `@dadl/preset-app` including all four;
- plugin implementations can implement kernel `Plugin` with
  `validate_section(section, root, diagnostics)` and `render_component(component, props)`
  hooks; analyzer invokes section hooks for enabled plugin-provided root sections and
  site build dispatches component nodes to enabled renderers returning markup/head/assets;
- `dadl-plugin-site` provides `@dadl/plugin-html` (HTML primitives/assets),
  `@dadl/plugin-site` (`site` section static builder) and `@dadl/preset-site`
  including html, site, docs, and particle-wordmark; `dadl build <model> --out <dir>`
  renders static pages/assets using the site model schema in
  [`docs/site.md`](site.md);
- `dadl-plugin-docs` provides `@dadl/plugin-docs` (`docs` Markdown collection/sidebar/
  TOC/link-routing/static docs pages) integrated into `dadl build`; schema in
  [`docs-plugin.md`](docs-plugin.md);
- `dadl-plugin-wordmark` provides `@dadl/plugin-particle-wordmark` (`particle_wordmark`
  component markup, head links, and bundled CSS/JS particle behavior); schema/example in
  [`wordmark-plugin.md`](wordmark-plugin.md);
- `dadl-plugin-wasm` executes integrity-verified external `.wasm` plugins through the
  kernel `Plugin` hook ABI: guest exports `memory` plus
  `dadl_validate(input_ptr,input_len)->i64` and
  `dadl_render_component(input_ptr,input_len)->i64`; input JSON is written at offset
  1024 (max 8 KiB), response `(ptr<<32)|len` JSON is bounded to 256 KiB. Validation
  responses are `{diagnostics:[{code,path,message}]}`; component responses are
  `{handled,html?,head_html?,assets?:[{path,content}]}`. Each hook runs in a fresh
  `wasmi` store/instance with 1,000,000 fuel and 1 MiB memory limit; invalid modules
  fail `DADL_INVALID_PLUGIN`, traps/fuel/memory/malformed responses fail
  `DADL_WASM_PLUGIN_ERROR`. Only permission-gated host imports are exposed:
  `dadl.env_read(ptr,len)` (manifest `environment` exact key or `*`),
  `dadl.fs_read(ptr,len)` (`filesystem` `read:<relative|*>`, safe path inside manifest
  directory, max 16 KiB), and `dadl.http_get(ptr,len)` (`network` `http:<host|*>`,
  HTTP(S) GET with 5s timeout and 16 KiB body bound, no redirects); denied/unsafe
  reads and HTTP failures return `0`;
- external plugin packages can be loaded from repeatable global
  `--plugin-dir <dir>` flags (JSON manifest + `.wasm` artifact, next to standard
  plugins). Manifest shape includes flattened metadata (`id`, `version`, `dadl`,
  required `manifest_version: 1`, required `abi` host ABI requirement such as `^1.0`,
  `description`, `sections`, `components`, `commands`, `includes`, `requires`) plus
  optional `permissions` (`filesystem`: `read:<safe-rel|*>`/`write:<safe-rel|*>`,
  `network`: `http:<host|*>`, `environment`: env name/`*`), required safe relative
  `entry` (`*.wasm`), and required `integrity` (`sha256:<64 lowercase hex>` matching
  artifact bytes). Unknown fields, invalid permissions, unsafe/missing entries, missing
  or unsupported `manifest_version`/`abi`, invalid dependency requirements, and digest
  mismatches report `DADL_INVALID_PLUGIN` at `external.<manifest>...` paths;
- declarations accept string ids or `{id, version?, config?}` mappings; unknown,
  malformed, duplicate, cyclic, schema/ABI-incompatible, and version-incompatible
  plugins report path-scoped diagnostics (`DADL_UNKNOWN_PLUGIN`/`DADL_INVALID_PLUGIN`);
- resolution expands includes/requires with dependencies before dependents, checks
  versioned dependency constraints transitively against the active manifest (reporting
  conflicts as `DADL_INVALID_PLUGIN`), and emits a deterministic `sha256:` lock hash over
  platform/ABI/manifest-schema versions plus ordered plugin id/version/dadl/abi/
  dependency constraints/config/permissions/integrity lines;
- `dadl.lock` (default beside the model) is a versioned JSON lockfile (`lock_version: 1`)
  storing platform/ABI/schema versions, `lock_hash`, and ordered plugin entries
  (`id`, `version`, `source`, `dadl`, `abi`, `manifest_version`, `includes`, `requires`,
  `config`, `permissions`, `entry`, `integrity`). `dadl plugins --model <path>
  --write-lock` writes/updates it (`--lockfile <path>` overrides location),
  `--check-lock`/`--frozen` verifies it without writing, and `dadl check`/`build`/`dev`
  plus runtime `load_model` automatically verify a sibling lockfile when present;
- model validation is capability-gated: a bare `version`+`application` envelope is
  valid, feature sections without enabled providers fail with
  `DADL_MISSING_CAPABILITY` naming provider/preset plugins, and existing section
  validators run only for enabled/declared sections;
- `dadl plugins [--model <path>] [--format human|json]` lists registry manifests or
  resolves a model's plugin lock; existing examples/templates declare
  `plugins: ["@dadl/preset-app"]`;
- plugin authors can scaffold and rebuild external WASM packages with
  `dadl plugin init <dir> [--id <id>]` and `dadl plugin build <dir>`; see
  [`plugin-authoring.md`](plugin-authoring.md) for the full manifest/WASM ABI,
  permissions, limits, and troubleshooting guide.

Standard application model analysis is plugin-owned: `@dadl/plugin-data-core`
normalizes entities/fields and validates computed expressions/cycles,
`@dadl/plugin-permissions` normalizes permissions, `@dadl/plugin-workflows`
normalizes workflows, and `@dadl/plugin-views` normalizes views through kernel
`compile_section`/`validate_model` hooks (shared helpers live in
`dadl-analyzer-support`). Disabled capability validators do not run.

The standard catalog also declares runtime/storage/web providers through manifest
`providers` metadata (`storage:memory`, `storage:postgres`, `runtime:http`,
`web-runtime:spa`). Normalized `ApplicationModel` stores resolved `plugins` ids and
`plugin_lock`; runtime startup rejects feature-bearing models whose required plugins
are not enabled (model plugins, `runtime:http`, `web-runtime:spa` for views, and the
adapter provider matching `StoragePort::provider_ids()`), while bare envelope models
remain usable for adapter-level tests. `@dadl/preset-app` includes all eight standard
application plugins.

Still proposed: physical crate/file split of runtime/storage implementations into
plugin modules (catalog and capability gating are complete; implementations remain the
static in-repo Rust tier), external JS/TS UI plugin loading, process plugins, and
additional UI components beyond the particle wordmark.

## Plugin manifest and capabilities

Each plugin package declares:

- `id`, `version`, `manifest_version`, compatible `dadl` platform range, compatible
  `abi` host ABI range, dependencies (optionally version-constrained);
- contributed capabilities and extension slots;
- configuration schema;
- optional trust requirements (filesystem/network/env access);
- entrypoints for build/runtime/UI targets.

Illustrative manifest shape:

```json
{
  "id": "@dadl/plugin-html",
  "version": "0.1.0",
  "dadl": "^0.1",
  "manifest_version": 1,
  "abi": "^1.0",
  "requires": [{ "id": "@dadl/plugin-site", "version": "^0.1" }],
  "capabilities": {
    "sections": ["site.pages"],
    "components": ["html.element", "html.asset"],
    "buildHooks": ["render_page"],
    "commands": ["build"]
  },
  "configSchema": {}
}
```

When a model uses a section, field type, component, command, or hook that no enabled
plugin provides, validation fails with a clear missing-capability diagnostic naming the
section/path and a suggested plugin. This replaces hardcoded "unknown property" errors
with capability-aware diagnostics.

## Extension points

Plugins may contribute any combination of:

- **Language/model**: document sections, field types, constraints, computed-expression
  functions, validation rules, workflow/permission extensions.
- **Data/runtime**: storage adapters, auth providers, HTTP routes/middleware, workflow
  actions, jobs/events, audit sinks.
- **Frontend/UI**: page kinds, HTML element primitives, components, CSS/theme tokens,
  assets/fonts, client behavior modules, routes, data bindings.
- **Build/tooling**: CLI commands, renderers/static-site generation, dev-server
  middleware, Studio panels/languages, templates, deploy targets.

Examples of a useful standard set:

| Plugin | Contributes |
|---|---|
| `@dadl/plugin-data-core` | `entities`, fields, constraints, computed fields/dependency graph |
| `@dadl/plugin-storage-memory` / `@dadl/plugin-storage-postgres` | storage port adapters (`storage:memory`, `storage:postgres`) |
| `@dadl/plugin-permissions` | role/record/field policy sections and enforcement |
| `@dadl/plugin-workflows` | workflow sections, guards, audit |
| `@dadl/plugin-runtime-http` | runtime HTTP server, CRUD/query endpoints, security |
| `@dadl/plugin-views` + `@dadl/plugin-web-runtime` | declarative table/form/card views and React renderer |
| `@dadl/plugin-html` | `html`, `css`, `js`, assets and arbitrary HTML primitives/escape hatches |
| `@dadl/plugin-site` | routes/pages, SPA/static build, hosting output |
| `@dadl/plugin-docs` | Markdown collections, docs layout/sidebar/TOC/link routing |
| `@dadl/plugin-particle-wordmark` | canvas particle-wordmark component and behavior |

## Loading and isolation tiers

1. **In-repo/static plugins (first implementation slice)**: Rust plugin traits/crates
   and TS/ESM frontend plugin modules registered through a manifest. Extract existing
   features behind plugin boundaries while keeping one fast workspace build.
2. **External JS/TS UI/build plugins**: packages loaded by the Node/Vite build host for
   components, assets, and renderers (the natural home for `html-js-css` and canvas
   components).
3. **Sandboxed runtime plugins**: WASM components via `wasmi` (`dadl-plugin-wasm`) for
   portable third-party validation/component extensions with explicit capabilities,
   permissions, limits, and deterministic lock hashes; currently `validate_section` and
   `render_component` hooks plus environment/filesystem read imports.
4. **Arbitrary language plugins (optional later)**: process protocol/JSON-RPC for
   tools/deployers that do not need in-process runtime access.

Security/trust is explicit at every tier: plugins declare capabilities/permissions,
lockfiles pin integrity, and build/runtime hosts reject undeclared side effects.

## Consequences

- A DADL model is portable only with its plugin manifest; diagnostics make missing
  plugins explicit.
- Existing DADL applications continue through an explicit `@dadl/preset-app` or
  standard plugin list; no silent built-in features.
- Landing-page features become ordinary plugins (HTML primitives, site routes/docs,
  particle-wordmark component) instead of special cases in the kernel.
- The kernel stays small enough to audit; arbitrary visuals/behaviors ship as plugins
  rather than expanding the core language forever.
