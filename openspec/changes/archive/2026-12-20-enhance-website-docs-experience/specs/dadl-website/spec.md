## ADDED Requirements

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
