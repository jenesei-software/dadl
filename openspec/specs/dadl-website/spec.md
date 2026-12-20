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

The website SHALL serve English docs at `/docs` and `/docs/:slug` and Russian docs at
`/docs/ru-RU` and `/docs/ru-RU/:slug` from `docs/en-US/` and `docs/ru-RU/`. Pages MUST
render grouped locale sidebars, TOC, callouts/Mermaid, locale-scoped search and
language switch, rewrite relative `.md` links inside the locale, open external links
in new tabs, and show localized not-found states.

#### Scenario: Documentation renders with navigation and TOC

- **WHEN** a visitor opens `/docs/runtime` or selects a document in the sidebar
- **THEN** the selected Markdown renders with its TOC and the sidebar highlights the active document

#### Scenario: Documentation renders localized grouped navigation and language switch

- **WHEN** a visitor opens `/docs/runtime` or `/docs/ru-RU/runtime` or selects a grouped sidebar document
- **THEN** the selected Markdown renders with locale-specific title/sidebar/TOC/search labels, its group heading and active state, and the language switch links to the same slug in the other locale

#### Scenario: Markdown links route internally

- **WHEN** a rendered documentation link points to another repository doc (for example `docs/language.md` or `../README.md`)
- **THEN** clicking it navigates to the corresponding `/docs/<slug>` route without a full page load

#### Scenario: Locale-scoped links, search, and language switching

- **WHEN** a visitor follows a relative docs link, searches, or switches language from a Russian or English doc
- **THEN** navigation stays inside the active locale with locale-prefixed URLs, search returns only that locale's documents, and the language switch opens the counterpart page (or locale overview) without a full reload

#### Scenario: Unknown route or doc is handled

- **WHEN** a visitor opens an unknown doc slug in either locale, an unknown locale path, or a non-docs unknown path
- **THEN** the app shows a clear localized not-found state with links back to that locale's docs/landing instead of crashing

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

The website test suite MUST include a parity harness building
`examples/website/dadl.yaml` and comparing generated static output with `apps/website`
for every English and Russian docs entry: page existence, localized
title/sidebar/groups/language switch/search/meta, heading ids/TOC, and links, plus
landing/not-found DOM, head/asset tags, and key CSS tokens.

#### Scenario: Static docs match website docs metadata and rendering

- **WHEN** the parity harness builds the declarative website and compares each generated docs page with `apps/website/src/docs.ts`
- **THEN** overview and every `docs/en-US/*.md` slug page exist with matching titles, sidebar/active entries, heading/TOC ids/text/levels, and normalized link targets/attributes

#### Scenario: Static landing and styles match prototype contract

- **WHEN** the parity harness compares generated landing/not-found HTML and CSS with `LandingPage.tsx`/prototype styles
- **THEN** stage/wordmark/Docs link/not-found semantic elements, head asset links, font query, palette tokens, and key stage/wordmark/not-found declarations match

#### Scenario: Static and React docs match for every locale

- **WHEN** the parity harness builds the declarative website and compares each generated English and Russian docs page with `apps/website/src/docs.ts`
- **THEN** every locale overview and slug page exists with matching localized titles, grouped sidebar/active entries, language-switch targets, headings/TOC ids/text/levels, metadata, and normalized link targets/attributes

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
landing, localized docs index/doc pages, and not-found routes. The production build
MUST emit static route HTML copies for `/docs`, `/docs/<slug>`, `/docs/ru-RU`, and
`/docs/ru-RU/<slug>` with baked localized route metadata while keeping the SPA shell and
assets.

#### Scenario: Route metadata updates and static route pages are emitted

- **WHEN** the SPA navigates between landing and docs routes, or `pnpm --dir apps/website build` completes
- **THEN** the document head matches the route title/description/canonical/OG/Twitter tags and `dist/docs/index.html` plus `dist/docs/<slug>/index.html` contain matching static metadata

#### Scenario: Localized metadata and static route pages are emitted

- **WHEN** the SPA navigates between landing and English/Russian docs routes, or `pnpm --dir apps/website build` completes
- **THEN** document head and baked static HTML match each locale's title/description/canonical/OG/Twitter metadata for docs index and every locale doc slug

### Requirement: Bundled documentation search

The documentation browser SHALL provide an accessible search input indexing bundled
docs by title, headings, and body text for the active locale, showing ranked result
links with excerpts and an explicit localized empty/no-results state; selecting a
result navigates to that doc route in the active locale without full reload.

#### Scenario: Search finds and navigates to matching docs

- **WHEN** a visitor enters a query matching a bundled document or heading
- **THEN** matching docs appear with excerpts, selecting one opens its `/docs/<slug>` route, and unknown queries show no-results feedback

#### Scenario: Search finds and navigates within the active locale

- **WHEN** a visitor searches in English or Russian for a matching local document or heading
- **THEN** matching locale docs appear with excerpts, selecting one opens its locale route, results do not leak the other locale, and unknown queries show localized no-results feedback

### Requirement: Mermaid diagram rendering

Markdown fenced blocks with language `mermaid` SHALL render as `.mermaid` diagram
containers and be rendered client-side by lazy-loaded Mermaid with dark theme; if
Mermaid loading/rendering fails the original diagram source MUST remain readable as
fallback text without breaking headings/TOC/link routing.

#### Scenario: Mermaid blocks render or fall back safely

- **WHEN** a document containing a `mermaid` fenced block loads and Mermaid is available or fails
- **THEN** the block is processed into a rendered diagram on success, or keeps readable source with a fallback state on failure, without affecting doc metadata/TOC

### Requirement: Bilingual documentation content and roadmap backlog

The repository documentation SHALL provide symmetric English and Russian bundles under
`docs/en-US/` and `docs/ru-RU/` for every bundled docs page (including the README
overview and concept page) with matching slugs, and the roadmap MUST record the
remaining X-01 follow-ups (cross-file model imports, stdio JSON-RPC LSP server,
expression/workflow-level stepping debugger) in the backlog.

#### Scenario: Every docs page has a Russian mirror and backlog entries are present

- **WHEN** the bundled English docs list under `docs/en-US/` is compared with `docs/ru-RU/*.md` and the roadmap is inspected
- **THEN** each English slug has a Russian file with the same slug/H1 structure, and the roadmap backlog names the cross-file imports, stdio LSP, and stepping debugger follow-ups

### Requirement: Responsive mobile website docs navigation

The React website docs browser MUST render a localized mobile Menu toggle controlling a
sidebar drawer with `aria-expanded`/`aria-controls` and `.docs-sidebar.open`, close the
drawer on Escape and route/locale changes, use vertical non-wrapping sidebar links, and
provide a compact single-row topbar with non-wrapping locale switch and landing action at
phone widths matching the static docs CSS contract.

#### Scenario: Mobile toggle and navigation close drawer

- **WHEN** a visitor opens docs at phone width and activates Menu, then navigates to another doc or presses Escape
- **THEN** the drawer opens with grouped vertical nav/search and closes on navigation/Escape while updating aria state

#### Scenario: Mobile static and React docs controls match

- **WHEN** the parity/build tests compare generated static docs markup/styles/script with the React docs output
- **THEN** both include the Menu toggle/sidebar id/aria contract, shared responsive CSS rules, and updated localized UI labels

### Requirement: Localized website docs navigation labels

The React website docs browser SHALL parse optional `navTitle`/`nav_title` front
matter from English and Russian docs sources and render it as the sidebar label,
falling back to the document title when absent. Page metadata, headings, TOC, and
search results MUST continue using the full document title.

#### Scenario: Website sidebar uses localized concise labels

- **WHEN** English and Russian docs front matter declare localized `navTitle` values
- **THEN** the React sidebar shows those concise labels for the active locale while document pages retain full titles and metadata

#### Scenario: Static and React navigation labels match

- **WHEN** parity tests compare generated static docs pages with the React docs browser
- **THEN** sidebar labels match across both renderers and locales
