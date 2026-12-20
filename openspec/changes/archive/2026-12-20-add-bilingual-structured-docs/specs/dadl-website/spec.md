## MODIFIED Requirements

### Requirement: Bundled Markdown documentation browser

The website SHALL expose English docs at `/docs` and `/docs/:slug` and Russian docs
at `/docs/ru-RU` and `/docs/ru-RU/:slug`, rendering bundled repository Markdown
(`docs/en-US/README.md`/`docs/en-US/*.md` and
`docs/ru-RU/README.md`/`docs/ru-RU/*.md`) with a deterministic
grouped sidebar (locale-specific group titles and page labels), document title,
rendered HTML (headings, lists, tables, code blocks, callouts, links, Mermaid
containers), heading table of contents, search scoped to the current locale, and a
language switch that preserves the current slug (falling back to the locale overview
when a translation is absent). Relative `.md` links MUST navigate inside the current
locale without full reload; external links MUST open in a new tab; unknown doc
slugs/locales/routes MUST show a clear localized not-found message with navigation
back.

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

### Requirement: Declarative static website parity harness

The website test suite MUST include a parity harness that builds
`examples/website/dadl.yaml` and compares generated static output against
`apps/website` source data/prototype for every English and Russian docs entry. For
every locale/slug it MUST assert page existence, localized title/sidebar group/active
state/language switch, search UI/meta, heading ids/TOC, and normalized rewritten
Markdown links; for landing/not-found it MUST assert matching semantic DOM elements,
head/asset tags, and key CSS tokens/declarations.

#### Scenario: Static docs match website docs metadata and rendering

- **WHEN** the parity harness builds the declarative website and compares each generated docs page with `apps/website/src/docs.ts`
- **THEN** overview and every `docs/en-US/*.md` slug page exist with matching titles, sidebar/active entries, heading/TOC ids/text/levels, and normalized link targets/attributes

#### Scenario: Static landing and styles match prototype contract

- **WHEN** the parity harness compares generated landing/not-found HTML and CSS with `LandingPage.tsx`/prototype styles
- **THEN** stage/wordmark/Docs link/not-found semantic elements, head asset links, font query, palette tokens, and key stage/wordmark/not-found declarations match

#### Scenario: Static and React docs match for every locale

- **WHEN** the parity harness builds the declarative website and compares each generated English and Russian docs page with `apps/website/src/docs.ts`
- **THEN** every locale overview and slug page exists with matching localized titles, grouped sidebar/active entries, language-switch targets, headings/TOC ids/text/levels, metadata, and normalized link targets/attributes

## ADDED Requirements

### Requirement: Bilingual documentation content and roadmap backlog

The repository documentation SHALL provide symmetric English and Russian bundles under
`docs/en-US/` and `docs/ru-RU/` for every bundled docs page (including the README
overview and concept page) with matching slugs, and the roadmap MUST record the
remaining X-01 follow-ups (cross-file model imports, stdio JSON-RPC LSP server,
expression/workflow-level stepping debugger) in the backlog.

#### Scenario: Every docs page has a Russian mirror and backlog entries are present

- **WHEN** the bundled English docs list under `docs/en-US/` is compared with `docs/ru-RU/*.md` and the roadmap is inspected
- **THEN** each English slug has a Russian file with the same slug/H1 structure, and the roadmap backlog names the cross-file imports, stdio LSP, and stepping debugger follow-ups
