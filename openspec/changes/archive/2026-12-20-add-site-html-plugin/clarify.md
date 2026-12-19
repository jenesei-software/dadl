# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Kernel hook** -> decision: add `Plugin` trait in `dadl-kernel` (`manifest()`, default no-op `validate_section(section: &str, root: &RawValue, diagnostics: &mut Vec<Diagnostic>)`); `PluginRegistry` stores manifests + optional `Arc<dyn Plugin>`; `register(manifest)` wraps a manifest-only plugin; `register_plugin(Arc<dyn Plugin>)`; `registry.plugin(id)` accessor. Analyzer, after resolving plugins, iterates declared root keys and for each enabled provider plugin calls `validate_section(key, root, &mut analyzer.diagnostics)`. Multiple plugins providing same section all run.
- **Site plugin crate** -> decision: new workspace crate `crates/dadl-plugin-site` (`dadl-plugin-site` lib `dadl_plugin_site`) depends on `dadl-kernel`, `dadl-parser`, `dadl-model` (diagnostics), `serde` (for build report serialization). Modules `html`, `site`, `render`, `lib`; `manifests()` returns html/site/preset-site; `register(&mut PluginRegistry)` registers three `Plugin` impls. `dadl-standard-plugins` depends on it; `standard_manifests()` includes site manifests; `standard_registry()` registers app manifests then site plugins.
- **Manifests** -> `@dadl/plugin-html` (version 0.1.0, dadl ^0.1, components `html.element`, `html.asset`), `@dadl/plugin-site` (sections `site`, requires `@dadl/plugin-html`, commands `build`), `@dadl/preset-site` (includes html + site). Preset app unchanged; lock hash unchanged.
- **Site schema** -> decision: `site` mapping allowed keys `title`, `lang`, `head`, `pages` (required non-empty), `routes` (required non-empty), `assets` (optional); page id `^[a-z][a-z0-9_-]*$`; page allowed keys `title`, `body` (required sequence of nodes); node mapping allowed keys `element` (required lowercase tag `^[a-z][a-z0-9-]*$`), `id`, `class`, `attributes` (mapping scalar values), `text` (scalar), `children` (sequence); `head` keys `meta` sequence mappings `{name?, property?, content}` (content required scalar), `fonts` sequence `{family required, weights? integer list, query? string}`, `stylesheets` string list, `scripts` string list; `routes` sequence `{path, page}` unique normalized paths starting `/` without traversal/query/hash/`*`; `assets` sequence `{path, content? , file?}` exactly one content/file, relative safe path normalized without leading slash/backslash/`..`/empty segments; file resolved relative to model directory and must be relative safe. Diagnostics code `DADL_INVALID_SITE` with paths under `site...`; validation still returns parsed `SiteSpec` for builder.
- **Build behavior** -> decision: `dadl build <path> --out <dir> [--format human|json]` reads source, runs `check_document` (plugin gating/validation), requires valid result and resolved site plugin (if no site section -> `DADL_INVALID_SITE` at `site`); builder writes routes to `index.html` or `<path>/index.html` (normalize leading/trailing slash), HTML5 `<!doctype html>` with escaped lang/title/charset/meta/font links/stylesheet links/script tags, body rendered from element tree; void tags list; font Google URL uses `query` if provided else `Family:wght@weights`; font entries also emit preconnect links once; assets inline content UTF-8 or file bytes copied (write bytes); ensure out paths stay inside out dir. Build report serializable `{pages: Vec<String>, assets: Vec<String>}` relative `/`-separated sorted/deterministic; CLI human `Built site to <out> (N pages, M assets)`, JSON `{valid:true, output, pages, assets}`; errors print diagnostics and exit 1. No files written if validation fails; file assets read/validated before writing; traversal rejected.
- **Tests** -> kernel tests plugin hook via custom plugin captured in analyzer? Kernel test registers plugin and manifest-only; analyzer site tests via `check_document`/`check_document_with_registry`; site crate unit tests parse/validate/build including escaping/assets/traversal; CLI build tests human/json/invalid/missing plugin; standard plugins/CLI plugin listing tests updated for 8 manifests.
- **Docs** -> add `docs/site.md`; update docs/plugins/language/devtools/roadmap/README.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Component plugins/wordmark | Dynamic components | P-06 follow-up; node schema only HTML elements now | architect |
| Docs Markdown dynamic routes | Docs site | P-05 follow-up | architect |
| Client-side JS integration hooks | Hydration | Static assets only; script tags raw | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
