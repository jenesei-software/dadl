## MODIFIED Requirements

### Requirement: Static docs rendering and link routing

`dadl build` MUST generate default-locale pages at `{base_path}/index.html` and
`{base_path}/{slug}/index.html`, and additional locale pages under `{base_path}/{code}`
using the same mapping. Each page MUST include localized chrome/metadata, grouped
sidebar and top-level section links, a slug-preserving language switch with overview
fallback, Markdown/TOC/heading ids, locale-aware internal `.md` routing, external
new-tab links, and deterministic merged build reports. When an effective site base
path is present (from `site.base_path` or build override), docs CSS/JS, navigation,
language switch, internal links, search URLs, metadata URLs, and landing/brand links
MUST carry that prefix while output file paths stay based on `docs.base_path`.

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
