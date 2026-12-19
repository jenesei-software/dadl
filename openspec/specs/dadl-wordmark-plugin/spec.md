# dadl-wordmark-plugin Specification

## Purpose
Define the particle-wordmark component plugin and declarative DADL website example
model that builds the interactive landing and documentation site.

## Requirements

### Requirement: Particle wordmark plugin component

`dadl-plugin-wordmark` SHALL provide `@dadl/plugin-particle-wordmark` (requires
html/site; component `particle_wordmark`), registered in standard registry and included
in `@dadl/preset-site`. Validation MUST enforce props (`text` required string, optional
1..=5 `#RRGGBB` colors, reject unknown with `DADL_INVALID_WORDMARK`). Renderer MUST
output `.wordmark-wrap` canvas/h1 markup, head/asset links, and CSS/JS implementing
particle behavior and reduced-motion fallback.

#### Scenario: Wordmark component renders with assets

- **WHEN** a site page declares `component: particle_wordmark` with valid props
- **THEN** validation succeeds and build output contains wordmark markup with escaped text, asset links, CSS, and particle JS asset

#### Scenario: Invalid wordmark props rejected

- **WHEN** a wordmark component omits text, uses invalid colors, or declares unknown props
- **THEN** validation fails with `DADL_INVALID_WORDMARK` diagnostics at the component props paths

### Requirement: Declarative DADL website example

The repository SHALL include `examples/website/dadl.yaml` enabling
`@dadl/preset-site` with landing route `/` (stage, particle wordmark with prototype
text/palette, Docs link to `/docs`, Google font/head, site CSS/scripts, not-found page)
and `docs` using `source_root: ../..` with sources `README.md` + `docs/*.md`, overview
`README.md`, base path `/docs`. Building MUST emit landing, `404.html`, repository docs
pages, and site/wordmark/docs assets in the merged report.

#### Scenario: Website model builds static landing and docs

- **WHEN** `dadl build examples/website/dadl.yaml --out <dist>` runs
- **THEN** validation/build succeed and outputs include landing, `404.html`, docs index, every repository `docs/*.md` slug page, site CSS/JS, and wordmark CSS/JS

#### Scenario: Website docs bundle repository Markdown

- **WHEN** the example website docs are built
- **THEN** the docs sidebar/pages cover `README.md` as overview plus all repository `docs/*.md` pages with rewritten internal `.md` links

#### Scenario: Website model rejects invalid component capability

- **WHEN** a site model declaring a component node does not enable its plugin/component renderer
- **THEN** validation or build fails with a clear missing/unknown component diagnostic without writing pages
