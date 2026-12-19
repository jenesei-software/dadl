# dadl-docs-plugin Specification

## Purpose
Define the docs plugin: `@dadl/plugin-docs` manifest, declarative Markdown docs
configuration/validation, static docs page generation, and build integration.

## Requirements

### Requirement: Docs plugin manifest and preset integration

`dadl-plugin-docs` SHALL provide `@dadl/plugin-docs` requiring `@dadl/plugin-html` and
`@dadl/plugin-site`, registered in `dadl-standard-plugins::standard_registry()` and listed
by `dadl plugins`. `@dadl/preset-site` MUST include `@dadl/plugin-docs` along with html
and site so site presets can declare `docs`; without docs capability `docs` MUST fail
with `DADL_MISSING_CAPABILITY`.

#### Scenario: Site preset includes docs capability

- **WHEN** a model enables `@dadl/preset-site` and declares a valid `docs` section
- **THEN** resolution includes html, site, docs, and preset-site, validation accepts docs, and `dadl plugins`/lock output reports them

#### Scenario: Missing docs plugin rejected

- **WHEN** a model declares `docs` without enabling `@dadl/plugin-docs` or preset-site
- **THEN** validation fails with `DADL_MISSING_CAPABILITY` at `docs`

### Requirement: Docs configuration and source validation

The docs plugin MUST validate `docs` sections (`title`, `brand`, `base_path`, optional
model-relative `source_root` allowing `..`, `sources`, `overview`, `stylesheets`,
`scripts`) with `DADL_INVALID_DOCS` path-scoped diagnostics, required non-empty safe
source patterns, and existing path checks. Sources resolve relative to `source_root`
(or model dir); missing roots/matches, duplicate slugs, unmatched overview, or
unreadable Markdown MUST fail `DADL_INVALID_DOCS` before writes.

#### Scenario: Valid docs declaration accepted

- **WHEN** a model declares safe sources/overview/base path/title/brand plus optional source root/stylesheet/script lists
- **THEN** validation accepts the docs section without diagnostics

#### Scenario: Sources resolve from explicit source_root

- **WHEN** docs sets a model-relative `source_root` (for example `../..`) and sources `README.md` + `docs/*.md`
- **THEN** build resolves those sources/patterns against that root and emits the overview and slug pages

#### Scenario: Invalid docs configuration or sources rejected

- **WHEN** docs config has unknown keys, unsafe/absolute/traversal sources, invalid/missing `source_root`, empty sources, or build resolution finds no files/duplicates/unmatched overview
- **THEN** validation/build fails with `DADL_INVALID_DOCS` at the offending docs/source path and writes no docs page

### Requirement: Static docs rendering and link routing

`dadl build` MUST generate static docs pages for overview (`{base_path}/index.html`) and
other docs (`{base_path}/{slug}/index.html`), `{base_path}/docs.css`, sidebar navigation,
Markdown HTML with heading ids/TOC (ATX and setext h2/h3 headings), internal `.md` link
routing, and external new-tab links. The build report MUST merge docs pages/assets
deterministically.

#### Scenario: Docs pages render with navigation, TOC, and routing

- **WHEN** a valid model with docs sources is built through `dadl build`
- **THEN** overview and doc pages/assets exist with rendered HTML, sidebar/TOC, heading anchors including setext headings, rewritten internal links, external link attrs, and report lists all pages/assets

#### Scenario: Build errors leave docs pages unwritten

- **WHEN** docs source resolution/rendering fails (missing/duplicate files, unmatched overview, unreadable file)
- **THEN** build exits non-zero with `DADL_INVALID_DOCS` diagnostics and no docs pages/assets are written
