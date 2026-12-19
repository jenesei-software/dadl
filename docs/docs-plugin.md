# Documentation Plugin

Status: implemented (`add-docs-plugin`).

`@dadl/plugin-docs` turns Markdown sources into static documentation pages inside a
site build. It requires `@dadl/plugin-html` and `@dadl/plugin-site`; `@dadl/preset-site`
includes docs along with site/html/particle-wordmark.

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

Without docs capability (`@dadl/plugin-docs` or `@dadl/preset-site`), declaring `docs`
fails with `DADL_MISSING_CAPABILITY` at `docs`.

## Configuration rules

- `title`: optional non-empty string, default `Documentation`.
- `brand`: optional non-empty string, default `DADL`.
- `base_path`: safe absolute non-root path (default `/docs`); no `..`, queries, or
  wildcards.
- `source_root`: optional model-relative directory path (default: model directory).
  `..` segments are allowed so a model under `examples/website` can bundle repository
  docs with `source_root: ../..`; absolute paths, backslashes, wildcards, queries, and
  trailing slashes are rejected. Missing/non-directory roots fail
  `DADL_INVALID_DOCS` at `docs.source_root` before writes.
- `sources`: required non-empty sequence of safe relative `.md` paths or a single-`*`
  filename pattern such as `docs/*.md` (the wildcard is only allowed in the final
  component); paths/patterns resolve relative to `source_root` (or the model directory
  when unset).
- `overview`: optional safe relative `.md` path choosing which matched source becomes
  the `overview` doc (default: `README.md` if matched, otherwise the first sorted file).
- `stylesheets` / `scripts`: optional sequences of non-empty URLs added to docs pages.

Invalid configuration or source resolution errors produce path-scoped
`DADL_INVALID_DOCS` diagnostics (`docs`, `docs.sources.N`, `docs.overview`, etc.).
Source resolution/read/render runs before docs files are written.

## Generated output

For each matched source:

- overview doc slug `overview` -> `{base_rel}/index.html` (e.g. `docs/index.html`);
- other docs use lowercased file stem -> `{base_rel}/{slug}/index.html`;
- `{base_rel}/docs.css` dark responsive docs stylesheet.

Each page includes:

- standalone HTML with dark docs shell, topbar brand/title/`Landing` link;
- sidebar ordered overview first then docs by slug, with active page marker;
- Markdown HTML (pulldown-cmark GFM tables, strikethrough, task lists, footnotes);
- H2/H3 heading ids and TOC links;
- internal relative `.md` links rewritten to `{base_path}/` for overview or
  `{base_path}/{slug}/` for other docs; anchors preserved; external http(s)/mailto links
  get `target="_blank" rel="noopener noreferrer"`.

`dadl build <model> --out <dist>` merges site and docs reports
(`pages`/`assets` sorted/deduplicated) and writes both into `<dist>`.

## Limitations / next steps

- No dynamic client-side router/search/versioning/Mermaid renderer; static pages only.
- Unknown-route 404 behavior depends on the static host; no plugin-generated SPA
  fallback yet.
- Theme is the plugin's dark docs CSS with optional extra stylesheet/script hooks.
