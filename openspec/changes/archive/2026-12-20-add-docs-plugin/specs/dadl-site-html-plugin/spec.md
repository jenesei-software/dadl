## MODIFIED Requirements

### Requirement: HTML and site plugin manifests

`dadl-plugin-site` SHALL provide `@dadl/plugin-html` (HTML primitive components),
`@dadl/plugin-site` (`site` section, requires html), and `@dadl/preset-site` (includes
html, site, and docs plugins), exposed through
`dadl-standard-plugins::standard_registry()` and `dadl plugins`. Models enabling
`@dadl/preset-site` MUST be able to declare `site` (and `docs` via the docs plugin) and
pass plugin gating; disabling site capability MUST fail with `DADL_MISSING_CAPABILITY`.

#### Scenario: Site preset enables site section

- **WHEN** a model declares `plugins: ["@dadl/preset-site"]` and a valid `site` section
- **THEN** validation succeeds, `site` is accepted, and `dadl plugins`/lock resolution includes html, site, docs, and preset-site

#### Scenario: Missing site plugin rejected

- **WHEN** a model declares a `site` section without enabling `@dadl/plugin-site`/preset-site
- **THEN** validation fails with `DADL_MISSING_CAPABILITY` at `site`
