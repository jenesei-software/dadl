# dadl-site-html-plugin Specification

## Purpose
Define the HTML/site plugin package: manifest presets, declarative `site` model
validation, static HTML/CSS/JS/asset generation, and CLI build behavior.

## Requirements

### Requirement: HTML and site plugin manifests

`dadl-plugin-site` SHALL provide `@dadl/plugin-html` (HTML primitive components),
`@dadl/plugin-site` (`site` section, requires html), and `@dadl/preset-site` (includes
html, site, docs, and particle-wordmark plugins), exposed through
`dadl-standard-plugins::standard_registry()` and `dadl plugins`. Models enabling
`@dadl/preset-site` MUST be able to declare `site`/`docs` and component nodes and pass
plugin gating; disabling site capability MUST fail with `DADL_MISSING_CAPABILITY`.

#### Scenario: Site preset enables site section

- **WHEN** a model declares `plugins: ["@dadl/preset-site"]` and a valid `site` section
- **THEN** validation succeeds, `site` is accepted, and `dadl plugins`/lock resolution includes html, site, docs, wordmark, and preset-site

#### Scenario: Missing site plugin rejected

- **WHEN** a model declares a `site` section without enabling `@dadl/plugin-site`/preset-site
- **THEN** validation fails with `DADL_MISSING_CAPABILITY` at `site`

### Requirement: Declarative site model validation

The site plugin SHALL validate `site` sections with path-scoped
`DADL_INVALID_SITE` diagnostics: unknown properties, invalid title/lang/head
meta/fonts/stylesheets/scripts, non-empty pages with valid ids and element node trees
(valid lowercase tags, scalar attributes/text, valid children), unique static routes
starting with `/` referencing declared pages, and assets with safe relative paths
exactly one of inline `content` or relative `file`.

#### Scenario: Valid site model accepted

- **WHEN** a model declares pages with nested HTML elements, head meta/fonts/stylesheets/scripts, static routes, and inline/file assets
- **THEN** validation accepts the site section and its plugin diagnostics are empty

#### Scenario: Invalid site model rejected

- **WHEN** site declarations contain unknown keys, invalid node/tag types, duplicate or malformed routes, unknown page references, unsafe asset paths, or missing asset content/file
- **THEN** validation fails with `DADL_INVALID_SITE` diagnostics at the offending site paths

### Requirement: Static site build and CLI

`dadl build <model> --out <dir> [--format human|json]` SHALL validate the model with
plugin gating and render every route/page to static HTML under `<dir>` (`/` ->
`index.html`, `/x` or `/x/` -> `x/index.html`), include head charset/meta/fonts/
stylesheets/scripts, escape text/attributes, write inline/file assets, reject path
traversal/missing files without writing outside `<dir>`, and emit a deterministic build
report (pages/assets).

#### Scenario: Build renders pages and assets

- **WHEN** a valid site model with routes, HTML nodes, head tags, and inline/file assets is built
- **THEN** expected HTML files/assets exist with escaped attributes/text, deterministic content, and report lists generated pages/assets

#### Scenario: Build rejects invalid or unsafe input

- **WHEN** the model is invalid, lacks a site section/capability, references an unsafe asset path or missing asset file
- **THEN** the command exits non-zero with diagnostics and writes no files outside the output directory

### Requirement: Site component nodes and renderer dispatch

`site.pages.*.body` nodes SHALL accept either `element` nodes or `component` nodes
(`component` name + optional `props` mapping); invalid/combined properties fail
`DADL_INVALID_SITE`. Site build MUST dispatch components to enabled plugin renderers,
inject markup/head, validate/write/dedupe returned assets, and fail `DADL_INVALID_SITE`
for unknown components or unsafe asset paths before writes.

#### Scenario: Component node renders through plugin

- **WHEN** a site page contains a component node whose plugin renderer returns markup/head/assets
- **THEN** built page HTML includes rendered markup/head, reported/written assets include component assets, and repeated use dedupes identical assets

#### Scenario: Unknown component or unsafe component asset rejected

- **WHEN** a site page references an unregistered component or a renderer returns an unsafe asset path
- **THEN** build fails with `DADL_INVALID_SITE` before writing pages/assets
