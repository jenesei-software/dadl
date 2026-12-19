## MODIFIED Requirements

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

## ADDED Requirements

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
