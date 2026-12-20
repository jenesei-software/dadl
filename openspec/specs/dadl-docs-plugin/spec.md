# dadl-docs-plugin Specification

## Purpose
Define the docs plugin: `@dadl/plugin-docs` manifest, declarative Markdown docs
configuration/validation, static docs page generation, and build integration.

## Requirements

### Requirement: Docs plugin manifest and preset integration

`dadl-plugin-docs` SHALL provide `@dadl/plugin-docs` requiring `@dadl/plugin-html` and
`@dadl/plugin-site`, registered in `dadl-standard-plugins::standard_registry()` and listed
by `dadl plugins`. `@dadl/preset-site` MUST include `@dadl/plugin-docs` along with html
and site so site presets can declare `docs`; without docs capability `docs` MUST fail
with `DADL_MISSING_CAPABILITY`.

#### Scenario: Site preset includes docs capability

- **WHEN** a model enables `@dadl/preset-site` and declares a valid `docs` section
- **THEN** resolution includes html, site, docs, and preset-site, validation accepts docs, and `dadl plugins`/lock output reports them

#### Scenario: Missing docs plugin rejected

- **WHEN** a model declares `docs` without enabling `@dadl/plugin-docs` or preset-site
- **THEN** validation fails with `DADL_MISSING_CAPABILITY` at `docs`

### Requirement: Docs configuration and source validation

The docs plugin MUST validate legacy and localized `docs` sections (including ordered
`locales` with safe sources, overview, and grouped `navigation`) with path-scoped
`DADL_INVALID_DOCS` diagnostics. Legacy single-language configs MUST remain valid with
unchanged slug/output behavior. Unknown keys, invalid locale codes, duplicate
slugs/items, missing or invalid sources/roots/overviews, or invalid navigation MUST
fail before any files are written.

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

`dadl build` MUST generate default pages at `{base_path}/index.html`/
`{base_path}/{slug}/index.html` and other locales under `{base_path}/{code}`, with
localized chrome/metadata, grouped navigation, slug-preserving language switch,
Markdown/TOC, locale-aware `.md` routing, external new-tab links, and deterministic
reports. An effective site base path MUST prefix docs URLs/assets; output paths stay
under `docs.base_path`.

#### Scenario: Docs pages render with navigation, TOC, and routing

- **WHEN** a valid model with docs sources is built through `dadl build`
- **THEN** overview and doc pages/assets exist with rendered HTML, sidebar/TOC, heading anchors including setext headings, rewritten internal links, external link attrs, and report lists all pages/assets

#### Scenario: Docs pages render localized navigation, language switch, and routing

- **WHEN** a valid localized model with multiple locales and Russian/English sources is built through `dadl build`
- **THEN** default and locale-prefixed overview/doc pages exist with localized sidebar groups/active state, same-page language-switch links (or locale overview fallback), localized labels/meta, heading anchors/TOC, rewritten locale-aware internal links, external link attrs, and deterministic report lists

#### Scenario: Docs output URLs honor effective base path

- **WHEN** docs are built with `site.base_path: /dadl` or a `/dadl` build override and docs `base_path: /docs`
- **THEN** pages still write to `docs/...` and `docs/ru-RU/...`, while page CSS/JS, sidebar/topnav/language links, rewritten `.md` links, search index URLs, metadata URLs, and brand/landing links use `/dadl/docs/...` and `/dadl/`

#### Scenario: Build errors leave docs pages unwritten

- **WHEN** docs source resolution/rendering/locale validation fails (missing/duplicate files, unmatched overview, unreadable file, invalid locale/navigation)
- **THEN** build exits non-zero with `DADL_INVALID_DOCS` diagnostics and no docs pages/assets are written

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

### Requirement: Responsive mobile docs navigation

Static docs pages MUST render a localized mobile Menu toggle (`Menu`/`Меню`) controlling
a sidebar drawer (`aria-expanded`, `aria-controls`, `.docs-sidebar.open`) with vertical
grouped navigation/search, vertical non-wrapping sidebar links, compact topbar that hides
secondary title on narrow screens, and non-wrapping locale switch/landing actions at
phone widths. Generated `docs.js` MUST toggle the drawer, close it on Escape, and keep
desktop layout/behavior unchanged.

#### Scenario: Mobile docs page starts with article content visible

- **WHEN** a docs page is opened at phone width with no menu interaction
- **THEN** the topbar controls fit in one compact row, the sidebar drawer is hidden, and the article is visible without scrolling past navigation

#### Scenario: Mobile menu toggle opens and closes drawer

- **WHEN** a visitor taps the localized Menu toggle or presses Escape
- **THEN** the sidebar opens/closes with `.open` and updated `aria-expanded`, showing vertical grouped navigation and search without horizontal link wrapping

### Requirement: Concise docs navigation labels

Docs Markdown front matter SHALL accept an optional `navTitle`/`nav_title` value used
as the sidebar navigation label, falling back to the document title when absent or
empty. The override MUST apply only to navigation rendering; page `title`/meta, H1,
TOC, and search entry titles MUST keep the full document title.

#### Scenario: navTitle overrides only the sidebar label

- **WHEN** a docs source declares `navTitle` in front matter alongside a different full title
- **THEN** the generated sidebar link uses the concise `navTitle`, while the page title/meta and article heading keep the full title

#### Scenario: Missing navTitle falls back to document title

- **WHEN** a docs source has no `navTitle` front matter
- **THEN** its sidebar link continues to use the document title
