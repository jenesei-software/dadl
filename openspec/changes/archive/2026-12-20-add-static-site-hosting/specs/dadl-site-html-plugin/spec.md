## MODIFIED Requirements

### Requirement: Static site build and CLI

`dadl build <model> --out <dir> [--format human|json]` SHALL validate the model with
plugin gating and render every route/page to static HTML under `<dir>` (`/` ->
`index.html`, `/x` or `/x/` -> `x/index.html`). When `site.not_found` names a declared
page, build MUST also render that page to `<dir>/404.html` and include it in the report.
Build MUST include head charset/meta/fonts/stylesheets/scripts, escape text/attributes,
write inline/file assets, reject path traversal/missing files without writing outside
`<dir>`, and emit a deterministic build report (pages/assets).

#### Scenario: Build renders pages and assets

- **WHEN** a valid site model with routes, HTML nodes, head tags, and inline/file assets is built
- **THEN** expected HTML files/assets exist with escaped attributes/text, deterministic content, and report lists generated pages/assets

#### Scenario: Build rejects invalid or unsafe input

- **WHEN** the model is invalid, lacks a site section/capability, references an unsafe asset path or missing asset file
- **THEN** the command exits non-zero with diagnostics and writes no files outside the output directory

#### Scenario: Not-found page builds to 404.html

- **WHEN** a valid site model declares `not_found: <page>` referencing a declared page
- **THEN** build emits `<dir>/404.html` with that page's head/body/component output and lists `404.html` in the build report

#### Scenario: Invalid not-found reference rejected

- **WHEN** `site.not_found` is not a non-empty string or references an undeclared page
- **THEN** validation fails with `DADL_INVALID_SITE` at `site.not_found`
