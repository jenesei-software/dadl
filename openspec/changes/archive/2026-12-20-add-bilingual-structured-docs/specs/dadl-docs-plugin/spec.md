## MODIFIED Requirements

### Requirement: Docs configuration and source validation

The docs plugin MUST validate `docs` sections (`title`, `brand`, `base_path`, optional
model-relative `source_root` allowing `..`, `sources`, `overview`, `stylesheets`,
`scripts`, plus optional `locales` with ordered locale entries `code`, `label`, `lang`,
`title`, `sources`, `overview`, and grouped `navigation`) with `DADL_INVALID_DOCS`
path-scoped diagnostics. Legacy single-language configurations without `locales` MUST
remain valid and preserve previous slug/output behavior. Locale codes MUST be unique
BCP-47-style language-region identifiers (for example `en-US`, `ru-RU`); each locale
MUST have non-empty safe source patterns, optional
safe overview path, and optional navigation groups with non-empty titles and valid
known slug items; unknown keys, duplicate locale codes/slugs, missing sources/roots,
unmatched overviews, or unreadable Markdown MUST fail before writes.

#### Scenario: Valid docs declaration accepted

- **WHEN** a model declares safe sources/overview/base path/title/brand plus optional source root/stylesheet/script lists
- **THEN** validation accepts the docs section without diagnostics

#### Scenario: Valid localized docs declaration accepted

- **WHEN** a model declares a `locales` list with safe sources, overviews, and grouped navigation items
- **THEN** validation accepts the docs section without diagnostics and locale pages resolve to their configured slugs

#### Scenario: Sources resolve from explicit source_root

- **WHEN** docs sets a model-relative `source_root` (for example `../..`) and sources `README.md` + `docs/*.md`
- **THEN** build resolves those sources/patterns against that root and emits the overview and slug pages

#### Scenario: Invalid docs configuration or sources rejected

- **WHEN** docs config has unknown keys, unsafe/absolute/traversal sources, invalid/missing `source_root`, duplicate locale codes, malformed/unknown navigation items, empty sources, or build resolution finds no files/duplicates/unmatched overviews
- **THEN** validation/build fails with `DADL_INVALID_DOCS` at the offending docs/locale/source/navigation path and writes no docs page

### Requirement: Static docs rendering and link routing

`dadl build` MUST generate static docs pages for the default locale at
`{base_path}/index.html` (overview) and `{base_path}/{slug}/index.html` (other docs),
and for additional locales under `{base_path}/{code}` using the same overview/slug
mapping. Each page MUST include localized `<html lang>`, title/description metadata,
brand/title chrome, grouped sidebar navigation (with active page), top-level section
links for navigation groups, a language switch linking the same slug in each other
locale (falling back to that locale's overview), localized TOC labels, Markdown HTML
with heading ids/TOC (ATX and setext h2/h3 headings), internal `.md` link routing in
the current locale, and external new-tab links. The build report MUST merge docs
pages/assets deterministically and keep legacy output paths/assets compatible.

#### Scenario: Docs pages render with navigation, TOC, and routing

- **WHEN** a valid model with docs sources is built through `dadl build`
- **THEN** overview and doc pages/assets exist with rendered HTML, sidebar/TOC, heading anchors including setext headings, rewritten internal links, external link attrs, and report lists all pages/assets

#### Scenario: Docs pages render localized navigation, language switch, and routing

- **WHEN** a valid localized model with multiple locales and Russian/English sources is built through `dadl build`
- **THEN** default and locale-prefixed overview/doc pages exist with localized sidebar groups/active state, same-page language-switch links (or locale overview fallback), localized labels/meta, heading anchors/TOC, rewritten locale-aware internal links, external link attrs, and deterministic report lists

#### Scenario: Build errors leave docs pages unwritten

- **WHEN** docs source resolution/rendering/locale validation fails (missing/duplicate files, unmatched overview, unreadable file, invalid locale/navigation)
- **THEN** build exits non-zero with `DADL_INVALID_DOCS` diagnostics and no docs pages/assets are written

## ADDED Requirements

### Requirement: Docs page enhancements and static search

The docs plugin MUST support optional YAML front matter (`title`, `seoTitle`,
`description`) removing it from rendered body, render `mermaid` fenced blocks as
`.mermaid` containers with readable fallback source, style Note/Tip/Warning/Danger
blockquotes as callouts, and emit a deterministic client search UI (localized input,
results container, and generated `{base_path}/docs.js` search/Mermaid script/index).
Legacy docs without front matter MUST derive titles from the first H1 as before.

#### Scenario: Front matter, callouts, Mermaid, and search payload render

- **WHEN** a docs source starts with front matter and contains a Note callout and a `mermaid` fenced block, or a legacy source has an H1 only
- **THEN** front-matter values set page title/description without appearing in the article, callout/Mermaid markup is emitted with fallback source, title falls back to H1 when absent, and the built docs pages include the search UI plus search/Mermaid script asset/index

### Requirement: Localized docs labels and metadata

Localized docs pages MUST use locale-specific HTML `lang`, page `title`/`description`
and Open Graph/Twitter meta tags, and built-in English/Russian UI labels for landing,
TOC, search, no-sections, and language switch targets so an English page and its
Russian counterpart render localized chrome without extra script execution.

#### Scenario: Localized metadata and chrome emitted per locale

- **WHEN** English and Russian docs pages are built for the same slug
- **THEN** each page has its own `lang`, localized title/description/OG/Twitter metadata, localized TOC/search/landing labels, and language switch anchors pointing at the other locale's page
