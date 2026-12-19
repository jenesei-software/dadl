## Goal

Add the declarative documentation plugin (`@dadl/plugin-docs`): model-declared Markdown
sources, Markdown/GFM rendering with sidebar/TOC and internal link routing, static
docs pages/assets via `dadl build`, and inclusion in `@dadl/preset-site`.

## Context

The site plugin can build static HTML pages/assets, but documentation pages are still a
manual React app. The landing/docs target needs docs collections from repository
Markdown generated declaratively by a plugin alongside site pages.

## In scope / out of scope

### In scope

- New `dadl-plugin-docs` crate with `@dadl/plugin-docs` manifest requiring HTML/site,
  `docs` section validation hook (`DADL_INVALID_DOCS`), and static docs builder.
- `docs` schema: `title`, `brand`, `base_path` (default `/docs`), `sources` (relative
  Markdown file paths / single-`*` filename patterns), `overview` (optional relative
  file), optional `stylesheets`/`scripts`.
- Source collection/resolution relative to model dir, slug/title derivation, overview
  selection, duplicate/unsafe source diagnostics.
- Markdown rendering via `pulldown-cmark` (GFM tables/strikethrough/tasklists),
  heading ids from H2/H3, TOC, sidebar navigation, dark docs layout CSS asset,
  internal relative `.md` link rewriting to `base_path` routes, external links
  `target=_blank rel=noopener noreferrer`, `docs.css` asset.
- CLI `dadl build` merges docs pages/assets with site build report; `@dadl/preset-site`
  includes `@dadl/plugin-docs`; standard registry/plugins CLI counts updated.
- Docs (`docs/docs-plugin.md`, site/plugins/roadmap/README updates) and tests.

### Out of scope

- Dynamic SPA client-side routing/404 fallback, docs search, Mermaid rendering, versioned
  docs, wordmark component plugin and landing example model.
- Node/Vite external plugins.

## Acceptance criteria

- [ ] `@dadl/plugin-docs` registered/listed via standard registry and `@dadl/preset-site`
  includes docs; models without docs capability fail `docs` with `DADL_MISSING_CAPABILITY`.
- [ ] `docs` section schema validation emits path-scoped `DADL_INVALID_DOCS` for malformed/
  unsafe config; source collection errors (no matches/duplicates/missing overview/file)
  fail before writing docs output.
- [ ] `dadl build` generates `docs` overview/slug pages with Markdown HTML, heading ids,
  sidebar/TOC, rewritten internal links, external link attrs, and docs CSS asset; report
  includes merged site+docs pages/assets.
- [ ] Tests/docs updated; fmt/clippy/workspace tests (PostgreSQL), website tests/build,
  and SDD/OpenSpec checks pass.

## Capabilities

### New Capabilities

- `dadl-docs-plugin`: docs section model, Markdown documentation generation, static
  docs layout/routing/assets, and build integration.

### Modified Capabilities

- `dadl-site-html-plugin`: `@dadl/preset-site` includes `@dadl/plugin-docs`.

## Assumptions

- Docs source patterns support literal relative `.md` paths and a single `*` wildcard in
  the final filename component (no `**`); paths resolve against the model directory.
- Docs pages are standalone static HTML using plugin dark docs CSS; landing site styles
  can coexist via docs plugin's own CSS/base path.
- Overview doc slug is `overview` and route `{base_path}/`; other docs use lowercased
  file stems and `{base_path}/{slug}/`.
