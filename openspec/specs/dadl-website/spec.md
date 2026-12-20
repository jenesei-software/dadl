# dadl-website Specification

## Purpose
Define the DADL website app: interactive particle-wordmark landing page, bundled
Markdown documentation browser, client routing, and build/hosting scripts.

## Requirements

### Requirement: Interactive DADL landing page

The website root `/` SHALL render the dark full-viewport DADL wordmark stage with a
canvas particle system matching the supplied prototype: text rasterization into grid
particles, spring/virtual-pointer/click physics, velocity-colored trails, click shock
waves, resize/font/visibility lifecycle cleanup, and a static render path when
`prefers-reduced-motion` is enabled. It MUST include a top-right navigation link to
`/docs`.

#### Scenario: Landing renders interactive wordmark

- **WHEN** a visitor opens `/`
- **THEN** the dark stage, DADL wordmark canvas, and Docs link render and the particle animation initializes safely (or falls back statically when canvas/reduced-motion applies)

#### Scenario: Landing cleanup and navigation

- **WHEN** the visitor navigates from `/` to `/docs` or unmounts the landing
- **THEN** animation frame/observers/listeners are cleaned up and the Docs route opens

### Requirement: Bundled Markdown documentation browser

The website SHALL expose `/docs` and `/docs/:slug` routes rendering bundled repository
Markdown (`README.md` and `docs/*.md`) with a deterministic sidebar document list,
document title, rendered HTML (headings, lists, tables, code blocks, links), and a
heading table of contents. Relative `.md` links MUST navigate to internal doc routes
without full reload; external links MUST open in a new tab; unknown doc slugs/routes
MUST show a clear not-found message with navigation back.

#### Scenario: Documentation renders with navigation and TOC

- **WHEN** a visitor opens `/docs/runtime` or selects a document in the sidebar
- **THEN** the selected Markdown renders with its TOC and the sidebar highlights the active document

#### Scenario: Markdown links route internally

- **WHEN** a rendered documentation link points to another repository doc (for example `docs/language.md` or `../README.md`)
- **THEN** clicking it navigates to the corresponding `/docs/<slug>` route without a full page load

#### Scenario: Unknown route or doc is handled

- **WHEN** a visitor opens an unknown doc slug or non-docs unknown path
- **THEN** the app shows a not-found state with a link back to docs/landing instead of crashing

### Requirement: Website workspace scripts and static hosting

The website MUST be a pnpm workspace app under `apps/website` with root scripts
`website:dev`, `website:build`, and `website:test`; `pnpm --dir apps/website build`
MUST emit an SPA `dist/index.html` + assets servable through
`dadl-runtime --web-dir apps/website/dist`. `dist` MUST be git-ignored and docs MUST
describe how to run/build it.

#### Scenario: Website builds and tests pass

- **WHEN** `pnpm --dir apps/website test` and `pnpm --dir apps/website build` run
- **THEN** component tests pass and Vite emits the production SPA bundle

#### Scenario: Static hosting works through runtime

- **WHEN** the built dist is served with `dadl-runtime --web-dir apps/website/dist`
- **THEN** `/` and `/docs/...` routes resolve through SPA fallback and load the website bundle

### Requirement: Declarative static website parity harness

The website test suite MUST include a parity harness that builds
`examples/website/dadl.yaml` and compares generated static output against
`apps/website` source data/prototype. For every repository docs entry it MUST assert
page existence, title/sidebar/active state, heading ids/TOC, and normalized rewritten
Markdown links; for landing/not-found it MUST assert matching semantic DOM elements,
head/asset tags, and key CSS tokens/declarations.

#### Scenario: Static docs match website docs metadata and rendering

- **WHEN** the parity harness builds the declarative website and compares each generated docs page with `apps/website/src/docs.ts`
- **THEN** overview and every `docs/*.md` slug page exist with matching titles, sidebar/active entries, heading/TOC ids/text/levels, and normalized link targets/attributes

#### Scenario: Static landing and styles match prototype contract

- **WHEN** the parity harness compares generated landing/not-found HTML and CSS with `LandingPage.tsx`/prototype styles
- **THEN** stage/wordmark/Docs link/not-found semantic elements, head asset links, font query, palette tokens, and key stage/wordmark/not-found declarations match

### Requirement: Website CI and static deployment workflow

The repository SHALL provide a root `website:build:dadl` script producing the static
declarative website into `dist-site/`, and GitHub Actions workflows that run Rust
fmt/clippy/tests with a PostgreSQL service, frontend tests/builds for web-runtime,
studio, and website, `website:parity`, build the static website artifact, and provide
a manual/main GitHub Pages deployment workflow.

#### Scenario: Local static website build script works

- **WHEN** `pnpm website:build:dadl` runs
- **THEN** `dist-site/index.html`, docs pages, CSS, and wordmark assets are emitted

#### Scenario: CI validates the full workspace and website

- **WHEN** `.github/workflows/ci.yml` runs on push/PR
- **THEN** Rust checks/tests use PostgreSQL service, frontend tests/builds and parity pass, and `dist-site` is uploaded as an artifact; Pages workflow builds and deploys that directory

### Requirement: Route SEO, Open Graph, and social preview metadata

The website SHALL update document title, meta description, canonical link, Open
Graph (`og:title`, `og:description`, `og:type`, `og:url`), and Twitter card tags for
landing, docs, doc pages, and not-found routes. The production build MUST emit static
route HTML copies for `/docs` and every `/docs/<slug>` with baked route metadata while
keeping the SPA shell and assets.

#### Scenario: Route metadata updates and static route pages are emitted

- **WHEN** the SPA navigates between landing and docs routes, or `pnpm --dir apps/website build` completes
- **THEN** the document head matches the route title/description/canonical/OG/Twitter tags and `dist/docs/index.html` plus `dist/docs/<slug>/index.html` contain matching static metadata

### Requirement: Bundled documentation search

The documentation browser SHALL provide an accessible search input indexing bundled
docs by title, headings, and body text, showing ranked result links with excerpts and
an explicit empty/no-results state; selecting a result navigates to that doc route
without full reload.

#### Scenario: Search finds and navigates to matching docs

- **WHEN** a visitor enters a query matching a bundled document or heading
- **THEN** matching docs appear with excerpts, selecting one opens its `/docs/<slug>` route, and unknown queries show no-results feedback

### Requirement: Mermaid diagram rendering

Markdown fenced blocks with language `mermaid` SHALL render as `.mermaid` diagram
containers and be rendered client-side by lazy-loaded Mermaid with dark theme; if
Mermaid loading/rendering fails the original diagram source MUST remain readable as
fallback text without breaking headings/TOC/link routing.

#### Scenario: Mermaid blocks render or fall back safely

- **WHEN** a document containing a `mermaid` fenced block loads and Mermaid is available or fails
- **THEN** the block is processed into a rendered diagram on success, or keeps readable source with a fallback state on failure, without affecting doc metadata/TOC
