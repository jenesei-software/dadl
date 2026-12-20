---
navTitle: "Docs plugin"
---

# Documentation Plugin

Status: implemented (`add-docs-plugin`, bilingual localization in
`add-bilingual-structured-docs`).

`@dadl/plugin-docs` turns Markdown sources into static documentation pages inside a
site build. It requires `@dadl/plugin-html` and `@dadl/plugin-site`; `@dadl/preset-site`
includes docs along with site/html/particle-wordmark.

Legacy single-language configuration remains valid:

```yaml
version: 1
plugins:
  - "@dadl/preset-site"
application:
  id: dadl-site
  name: DADL Website
site:
  # landing pages/routes/assets
docs:
  title: Documentation
  brand: DADL
  base_path: /docs
  # source_root: ../.. # optional, model-relative trusted directory
  sources:
    - README.md
    - docs/*.md
  overview: README.md
  # optional:
  # stylesheets: [/custom.css]
  # scripts: [/custom.js]
```

Localized documentation uses an ordered `locales` list instead of top-level
`sources`/`overview`:

```yaml
docs:
  brand: DADL
  base_path: /docs
  source_root: ../..
  locales:
    - code: en-US
      label: English
      lang: en-US
      title: Documentation
      sources:
        - docs/en-US/README.md
        - docs/en-US/*.md
      overview: docs/en-US/README.md
      navigation:
        - title: Getting started
          items: [overview, concept]
        - title: Guide
          items: [language, runtime, studio]
    - code: ru-RU
      label: Русский
      lang: ru-RU
      title: Документация
      sources:
        - docs/ru-RU/README.md
        - docs/ru-RU/*.md
      overview: docs/ru-RU/README.md
      navigation:
        - title: Начало работы
          items: [overview, concept]
        - title: Руководство
          items: [language, runtime, studio]
```

Without docs capability (`@dadl/plugin-docs` or `@dadl/preset-site`), declaring `docs`
fails with `DADL_MISSING_CAPABILITY` at `docs`.

## Configuration rules

- `title`: optional non-empty string, default `Documentation`.
- `brand`: optional non-empty string, default `DADL`.
- `base_path`: safe absolute non-root path (default `/docs`); no `..`, queries, or
  wildcards. The docs mount/output path; if the model declares a valid
  `site.base_path` (or `dadl build --base-path` is used), emitted docs URLs inherit that
  public prefix while output files remain under `docs.base_path` (`docs/...`).
- `source_root`: optional model-relative directory path (default: model directory).
  `..` segments are allowed so a model under `examples/website` can bundle repository
  docs with `source_root: ../..`; absolute paths, backslashes, wildcards, queries, and
  trailing slashes are rejected. Missing/non-directory roots fail
  `DADL_INVALID_DOCS` at `docs.source_root` before writes.
- `sources`: required non-empty sequence of safe relative `.md` paths or a single-`*`
  filename pattern such as `docs/*.md` (the wildcard is only allowed in the final
  component); paths/patterns resolve relative to `source_root` (or the model directory
  when unset). Required per locale when `locales` is used; top-level `sources`/
  `overview` cannot be combined with `locales`.
- `overview`: optional safe relative `.md` path choosing which matched source becomes
  the `overview` doc (default: `README.md` if matched, otherwise the first sorted file).
- `stylesheets` / `scripts`: optional sequences of non-empty URLs added to docs pages.
- `locales`: optional non-empty ordered sequence of locale mappings with unique
  BCP-47-style codes (`en-US`, `ru-RU`), optional `label`/`lang`/`title` (default code
  / top-level title), required `sources`, optional `overview`, and optional grouped
  `navigation` (`{title, items}` where items are unique lowercase page slugs). The
  first locale is the default and outputs at `base_path`; other locales output under
  `base_path` plus their code.

Unknown keys or invalid/missing sources, roots, overviews, locale codes, duplicate
slugs/navigation items, or navigation entries referencing unknown slugs produce
path-scoped `DADL_INVALID_DOCS` diagnostics (`docs`, `docs.sources.N`,
`docs.locales.N.code`, `docs.locales.N.navigation.G.items.I`, etc.). Source
resolution/read/render and validation run before any docs files are written.

## Generated output

For each locale and matched source:

- default-locale overview slug `overview` -> `{base_rel}/index.html` (for example
  `docs/index.html`);
- default-locale other docs use lowercased file stem -> `{base_rel}/{slug}/index.html`;
- additional locales use the same mapping under `{base_rel}/{code}/...` (for example
  `/docs/ru-RU/index.html`, `/docs/ru-RU/language/index.html`);
- `{base_rel}/docs.css` dark responsive docs stylesheet and `{base_rel}/docs.js`
  generated locale search index plus search/Mermaid/mobile-menu runtime script.

Each page includes:

- localized `<html lang="...">`/`data-docs-locale`, title/description/Open
  Graph/Twitter metadata built from optional YAML front matter (`title`, `navTitle`/
  `nav_title`, `seoTitle`, `description`) with H1/first-paragraph fallback; `navTitle`
  overrides only the sidebar navigation label (falling back to the document title),
  while page title/meta, H1, TOC, and search entry titles keep the full title; front
  matter never renders in the article body;
- standalone HTML with dark docs shell, topbar brand/localized title, top-level group
  links, locale switch (`EN-US` / `RU-RU`) preserving the current slug (or falling
  back to that locale's overview), and localized `Landing`/`На главную` link;
- responsive mobile navigation: a localized `Menu`/`Меню` button (`aria-controls`/
  `aria-expanded`) opens the sidebar (`#docs-sidebar`) as a fixed vertical drawer with
  search/grouped links; the phone topbar stays compact in one row (title hidden, locale
  switch and landing non-wrapping) and the article is visible immediately. `docs.js`
  toggles the drawer, closes it on Escape, and locks body scroll while open; desktop
  layout is unchanged;
- sidebar search UI plus grouped navigation from `navigation` (active page marker,
  localized fallback group for unlisted docs, or a flat legacy list when navigation is
  omitted) and a locale search results container;
- Markdown HTML (pulldown-cmark GFM tables, strikethrough, task lists, footnotes);
- H2/H3 heading ids and localized TOC labels;
- `Note`/`Tip`/`Warning`/`Danger` (and Russian `Примечание`/`Совет`/`Внимание`/
  `Осторожно`) blockquotes styled as callouts;
- `mermaid` fenced blocks emitted as `.mermaid` containers with readable source
  fallback; `docs.js` lazily loads Mermaid and marks rendered/error state;
- internal relative `.md` links rewritten inside the current locale (overview ->
  `{locale_base}/`, other docs -> `{locale_base}/{slug}/`); anchors preserved;
  external http(s)/mailto links get `target="_blank" rel="noopener noreferrer"`.

`dadl build <model> --out <dist>` merges site and docs reports
(`pages`/`assets` sorted/deduplicated) and writes both into `<dist>`. Legacy
single-locale models keep the same page paths and `docs/docs.css` asset, and also emit
`docs/docs.js` for search/Mermaid.

With a site base path `/dadl` (from `site.base_path` or CLI `--base-path`, for example
`dadl build examples/website/dadl.yaml --out dist-site --base-path /dadl`), docs pages
are still written to `docs/index.html`, `docs/<slug>/index.html`, and
`docs/ru-RU/...`, while docs CSS/JS URLs, sidebar/topnav/language-switch links,
rewritten internal `.md` links, search index URLs in `docs.js`, metadata URLs, and
brand/landing links use `/dadl/docs/...` and `/dadl/`. The CLI override wins over the
model value and applies to both site and docs in one build.

## Limitations / next steps

- Search is client-side over the generated index; no server-side search backend,
  versioning, or docs-history routing yet.
- Mermaid rendering depends on loading the Mermaid ESM module at runtime; failures keep
  readable source/error state and do not break TOC/search.
- Unknown-route 404 behavior depends on the static host; no plugin-generated SPA
  fallback yet.
- Theme is the plugin's dark docs CSS with optional extra stylesheet/script hooks.
