## Goal

Replace the long document H1 headings used as sidebar menu labels with concise,
localized navigation labels so the docs menu is easy to scan on desktop and mobile.

## Context

The sidebar currently shows each document's full title (for example
`DADL --- concept and platform implementation plan` or
`Data Engine storage-port design`), which wraps and reads poorly in the mobile
drawer and desktop sidebar. Pages should keep their full titles/metadata while the
navigation shows short labels.

## In scope / out of scope

### In scope

- Support optional Markdown front matter `navTitle` / `nav_title` in the docs plugin
  and React website docs browser; use it for sidebar/navigation labels only, falling
  back to the document title when absent.
- Add concise English and Russian `navTitle` front matter to every bundled docs page,
  including the overview (`Overview` / `Обзор`) and short names for guide/platform
  pages.
- Keep page `<title>`, meta tags, H1 article heading, TOC, and full-text search titles
  unchanged.
- Update plugin/website tests and docs documentation.

### Out of scope

- Changing document H1 headings, page slugs, URLs, navigation grouping, or search
  ranking/content.
- Renaming Markdown filenames or restructuring docs sections.

## Acceptance criteria

- [ ] Docs Markdown front matter supports `navTitle`/`nav_title`; sidebar entries use
      it when present and fall back to the document title otherwise, without altering
      page titles/meta/H1/search titles.
- [ ] Every English and Russian docs page carries a concise localized `navTitle`; the
      sidebar menu lists readable labels (for example `Overview`, `Language reference`,
      `Runtime API`, `Обзор`, `Справочник языка`) on both static pages and React app.
- [ ] Static docs plugin tests, React website tests, and parity tests cover `navTitle`
      rendering and concise labels; docs documentation describes the new field.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dadl-docs-plugin`: front matter `navTitle` override for sidebar labels.
- `dadl-website`: React docs browser parses and renders localized `navTitle` sidebar
  labels in parity with static docs.

## Assumptions

- `navTitle` only affects navigation/sidebar labels; missing or empty values fall back
  to the existing document title.
- Front matter is YAML-like key/value lines already parsed by both implementations;
  `navTitle` and `nav_title` are accepted aliases.
