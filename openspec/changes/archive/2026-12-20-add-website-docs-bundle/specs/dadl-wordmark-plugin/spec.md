## MODIFIED Requirements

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
