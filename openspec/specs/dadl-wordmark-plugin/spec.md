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
`@dadl/preset-site` with landing route `/` (stage element, particle wordmark component
with prototype text/palette, Docs link to `/docs`, Google font/head and site CSS asset)
and `docs` sources `README.md` + `docs/*.md` with overview `README.md` at base path
`/docs`. Building it MUST emit the landing page plus docs overview/slug pages and all
site/wordmark/docs assets in the merged report.

#### Scenario: Website model builds static landing and docs

- **WHEN** `dadl build examples/website/dadl.yaml --out <dist>` runs
- **THEN** validation/build succeed and `<dist>/index.html`, `<dist>/docs/index.html`, docs slug pages, `<dist>/site.css`, and wordmark CSS/JS assets contain the expected landing/docs content and links

#### Scenario: Website model rejects invalid component capability

- **WHEN** a site model declaring a component node does not enable its plugin/component renderer
- **THEN** validation or build fails with a clear missing/unknown component diagnostic without writing pages
