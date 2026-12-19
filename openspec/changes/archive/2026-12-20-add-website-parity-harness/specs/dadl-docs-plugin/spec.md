## MODIFIED Requirements

### Requirement: Static docs rendering and link routing

`dadl build` MUST generate static docs pages for overview (`{base_path}/index.html`) and
other docs (`{base_path}/{slug}/index.html`), `{base_path}/docs.css`, sidebar navigation,
Markdown HTML with heading ids/TOC (ATX and setext h2/h3 headings), internal `.md` link
routing, and external new-tab links. The build report MUST merge docs pages/assets
deterministically.

#### Scenario: Docs pages render with navigation, TOC, and routing

- **WHEN** a valid model with docs sources is built through `dadl build`
- **THEN** overview and doc pages/assets exist with rendered HTML, sidebar/TOC, heading anchors including setext headings, rewritten internal links, external link attrs, and report lists all pages/assets

#### Scenario: Build errors leave docs pages unwritten

- **WHEN** docs source resolution/rendering fails (missing/duplicate files, unmatched overview, unreadable file)
- **THEN** build exits non-zero with `DADL_INVALID_DOCS` diagnostics and no docs pages/assets are written
