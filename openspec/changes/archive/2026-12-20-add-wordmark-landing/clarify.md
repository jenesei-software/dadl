# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Kernel component API** -> decision: kernel adds `ComponentAsset { path:String, content:Vec<u8> }`, `ComponentRender { html:String, head_html:String, assets:Vec<ComponentAsset> }`, `Plugin::render_component(&self, component, props: Option<&RawValue>) -> Result<Option<ComponentRender>, Diagnostic>` default Ok(None); `PluginRegistry::render_component` iterates plugins in BTreeMap id order and returns first Some/Err; unknown returns Ok(None). Requires RawValue/Diagnostic already kernel deps.
- **Site component nodes** -> decision: node mapping allows either `element` (with existing keys id/class/attributes/text/children) or `component` + optional `props` (must be mapping; props arbitrary RawValue cloned); unknown/combined properties `DADL_INVALID_SITE`. Site builder uses `build_site_with_registry(source, format, model_dir, out_dir, registry)`; `build_site` uses empty registry. Rendering all pages into memory first; component renderer called; missing renderer/Err -> `DADL_INVALID_SITE` at node path before writes; returned html inserted (indented), head_html appended to page head before `</head>`, assets validated safe relative paths and collected/deduped (conflicting same-path content error); component assets added to sorted build report assets/written.
- **Wordmark plugin crate** -> decision: `crates/dadl-plugin-wordmark` depends kernel/model/parser; manifest `@dadl/plugin-particle-wordmark` version 0.1.0 dadl ^0.1, sections `["site"]` (validation hook), components `["particle_wordmark"]`, requires html+site. `validate_section("site")`: walk `site.pages.*.body` recursively; for `component == "particle_wordmark"` validate props mapping: `text` required non-empty string; optional `colors` sequence 1..=5 hex `#RRGGBB`; unknown props/key wrong types -> `DADL_INVALID_WORDMARK` at `site.pages.<page>.body...props.<key>`. Renderer ignores invalid props (validated first); markup `<div class="wordmark-wrap" data-wordmark-text="..." data-wordmark-colors="csv"><canvas class="wordmark-canvas" aria-hidden="true"></canvas><h1 class="wordmark">text</h1></div>`; head_html links `/assets/particle-wordmark.css` and `<script src="/assets/particle-wordmark.js" defer></script>`; assets include_str CSS/JS files. JS ports LandingPage.tsx behavior to vanilla DOM: query `.wordmark-wrap`, read data attrs/default palette, canvas 2d, offscreen text rasterization (computed styles), grid step/dot, scatter, tick with virtual Lissajous pointer/reduced motion, pointer interactions on closest `#stage`/parent, click rings, Intersection/Resize/fonts observers, pagehide cleanup; CSS ports wordmark rules. Tests for validation/render/asset content.
- **Registry/preset** -> decision: site `@dadl/preset-site` includes html, site, docs, particle-wordmark (id literal); standard crate depends wordmark, standard_manifests includes wordmark, standard_registry registers it; plugin order/counts updated (10 manifests sorted ids: data-core, docs, html, particle-wordmark, permissions, site, views, workflows, preset-app, preset-site); CLI plugins tests updated; site crate test registers dummy docs+wordmark descriptors for preset resolution.
- **Landing example** -> decision: `examples/website/dadl.yaml` uses preset-site; application id `dadl-website`, name `DADL Website`; site title `DADL`, lang `en`, head meta viewport, Bricolage Grotesque font query `Bricolage+Grotesque:opsz,wght@12..96,800`, stylesheet `/site.css`; landing page main#stage.stage with component particle_wordmark props text DADL palette 5 colors and `<a class="landing-docs-link" href="/docs">Docs</a>`; route `/`; asset site.css with prototype root/body/stage/landing-docs-link CSS (html/body height, margin, bg #0e0f12, ink #f3f2ee, display font, overflow hidden; stage flex center full viewport padding; docs link top-right styles). Docs section title Documentation brand DADL base_path /docs sources README.md+docs/*.md overview README.md.
- **CLI build** -> decision: run_build uses `standard_registry()` for site build; docs build unchanged; site builder component assets merged; docs plugin writes docs pages. CLI test builds examples/website model to temp out asserting files/report; site/wordmark tests; analyzer test missing/unknown component/wordmark props.
- **Docs** -> decision: new `docs/wordmark-plugin.md`; update docs/site.md (component nodes/preset), docs/docs-plugin.md maybe preset wording, docs/plugins.md status, docs/language.md, docs/devtools.md build example, docs/roadmap.md P-06 status, README docs list/usage.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Browser visual/screenshot parity | Pixel behavior | DOM/asset/ALGORITHM tests here; visual harness follow-up | architect |
| External Node/Vite plugins | Third-party UI packages | Out of scope | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
