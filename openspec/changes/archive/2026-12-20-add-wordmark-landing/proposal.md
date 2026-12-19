## Goal

Add component-node rendering to the site build, implement the
`@dadl/plugin-particle-wordmark` component plugin, and check in a declarative DADL
website model (`examples/website/dadl.yaml`) that builds the interactive landing +
docs site.

## Context

The site plugin renders HTML element trees and the docs plugin renders Markdown docs,
but there is no plugin component path or interactive wordmark yet. This slice completes
the declarative landing acceptance target using plugin components and bundled assets.

## In scope / out of scope

### In scope

- Kernel component extension hook: `ComponentRender`/`ComponentAsset` types and
  `Plugin::render_component` + registry dispatch.
- Site plugin component nodes (`component` + `props`) alongside `element` nodes;
  component renderers contribute markup, head HTML, and assets; site builder validates
  safe component asset paths, dedupes assets, and renders all pages before writes.
- `dadl-plugin-wordmark` crate with `@dadl/plugin-particle-wordmark`: validates
  `particle_wordmark` props (`text`, `colors`) via site-section hook, renders
  `.wordmark-wrap`/canvas/h1 markup, emits wordmark CSS/JS assets (particle
  rasterization, palette, spring/pointer/click physics, rings, reduced-motion,
  Intersection/Resize/fonts lifecycle, pagehide cleanup) and head tags.
- Add wordmark plugin to `@dadl/preset-site` and standard registry/CLI listings.
- Declarative `examples/website/dadl.yaml` with landing page (stage, wordmark
  component, Docs link, site CSS asset, fonts/head), docs sources (`README.md`,
  `docs/*.md`, overview README), routes/assets; build test/parity assertions and docs.
- Docs updates and `dal build examples/website/dadl.yaml` verification.

### Out of scope

- Executing the generated JS in a real browser/visual screenshot harness (DOM/asset and
  algorithm assertions included; browser E2E/visual regression remains follow-up).
- Node/Vite external plugin loading, client hydration framework, docs search/Mermaid.

## Acceptance criteria

- [ ] Site model accepts a `component` node with props, dispatches to enabled plugin
  renderers, injects returned markup/head, writes returned assets safely, and rejects
  unknown components/unsafe asset paths.
- [ ] `@dadl/plugin-particle-wordmark` validates wordmark props, renders landing
  markup/assets, is listed/resolved in preset-site/standard registry, and includes the
  complete particle canvas behavior with reduced-motion fallback.
- [ ] `examples/website/dadl.yaml` validates and `dadl build examples/website/dadl.yaml
  --out <dir>` produces landing HTML with stage/wordmark/Docs link/Google font/site CSS
  plus docs index/slug pages and assets.
- [ ] Tests/docs updated; fmt/clippy/workspace tests (PostgreSQL), website tests/build,
  and OpenSpec/SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-wordmark-plugin`: particle wordmark plugin manifest/props/markup/assets and
  declarative website example model with landing+docs build behavior.

### Modified Capabilities

- `dadl-plugin-kernel`: add component render hook (`Plugin::render_component`, registry
  dispatch, `ComponentRender`/`ComponentAsset`).
- `dadl-site-html-plugin`: component nodes + renderer dispatch/assets; preset-site
  includes wordmark plugin.

## Assumptions

- Component props are opaque `RawValue` validated by the component plugin; wordmark
  props are `text` (required string) and `colors` (optional 1..=5 hex color strings
  defaulting to prototype palette).
- Wordmark plugin CSS/JS assets live under `assets/particle-wordmark.css|js`; head HTML
  links them. Landing site model provides root/stage/docs-link CSS via its own inline
  asset `site.css`.
- Website example docs sources bundle repository README.md and docs/*.md; docs plugin
  behavior is reused unchanged.
