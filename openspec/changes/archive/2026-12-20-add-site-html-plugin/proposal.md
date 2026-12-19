## Goal

Add the first frontend/site plugin slice: `@dadl/plugin-html`, `@dadl/plugin-site`,
`@dadl/preset-site`, declarative `site` model validation, and static HTML/CSS/JS/asset
build output via a new `dadl build` CLI command.

## Context

Standard app plugins are extracted and the kernel supports capability-gated sections,
but there is no frontend/site capability yet. The declarative landing target needs a
site model (routes/pages/HTML elements/assets) rendered to static files before docs and
wordmark components are added.

## In scope / out of scope

### In scope

- Kernel `Plugin` validation hook for plugin-provided sections (`validate_section`);
  analyzer invokes enabled plugins' hooks for declared sections.
- New `dadl-plugin-site` crate with `@dadl/plugin-html` (HTML primitive components),
  `@dadl/plugin-site` (`site` section, requires html, static site command capability),
  `@dadl/preset-site` (includes html + site), registered in
  `dadl-standard-plugins::standard_registry()`.
- `site` model section: title/lang/head (meta/fonts/stylesheets/scripts), pages with
  declarative HTML element trees (tag/id/class/attributes/text/children), static
  routes, and assets (inline content or relative source file) with path-safety and
  `DADL_INVALID_SITE` diagnostics.
- Static site builder and `dadl build <model> --out <dir> [--format human|json]`:
  renders deterministic HTML pages/head tags/escaped text/attrs, writes assets, rejects
  invalid models/missing site/traversal/missing asset files.
- Docs (`docs/site.md`, docs/plugins/language/devtools/roadmap/README) and tests.

### Out of scope

- Custom component plugins (wordmark) / runtime JS component lifecycle (next slice).
- Docs/Markdown collection plugin and dynamic route params (next slice).
- Vite/Node external plugin loading and client-side SPA hydration; this slice emits
  static multi-page HTML+assets.

## Acceptance criteria

- [ ] Kernel supports section validation hooks and analyzer calls enabled plugins'
  validators for plugin-provided root sections.
- [ ] `@dadl/plugin-html`, `@dadl/plugin-site`, `@dadl/preset-site` are registered,
  listed by `dadl plugins`, resolve with stable lock hash, and validate/reject `site`
  sections with path-scoped `DADL_INVALID_SITE` diagnostics.
- [ ] `dadl build` renders valid site models into deterministic static HTML/CSS/JS/
  assets (escaping, head meta/fonts/styles/scripts, routes, inline/file assets) and
  fails on missing plugin/section/asset or traversal.
- [ ] Docs/website updated; fmt/clippy/workspace tests (PostgreSQL), CLI build tests,
  and OpenSpec/SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-site-html-plugin`: HTML/site/preset-site plugin manifests, `site` model
  validation, static HTML builder, and `dadl build` behavior.

### Modified Capabilities

- `dadl-plugin-kernel`: add plugin section validation hooks invoked by analyzer.

## Assumptions

- Static multi-page output suffices for P-04; docs/wordmark components will extend the
  site builder in follow-up changes.
- HTML nodes use `element`/`id`/`class`/`attributes`/`text`/`children` mappings;
  arbitrary CSS/JS/assets are opaque asset content (inline or relative file path).
- Route `/` maps to `index.html`; `/x` or `/x/` maps to `x/index.html`; assets are
  relative output paths; paths containing `..`/absolute/backslash are rejected.
