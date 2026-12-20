---
navTitle: "Site plugin"
---

# Declarative Site Plugin

Status: implemented static-site foundation (`add-site-html-plugin`), docs/wordmark
component plugins included in the site preset (`add-docs-plugin`, `add-wordmark-landing`).

The site plugin package (`crates/dadl-plugin-site`) provides:

- `@dadl/plugin-html` — HTML element/asset primitives (`html.element`, `html.asset`);
- `@dadl/plugin-site` — root `site` section and static build capability (requires
  `@dadl/plugin-html`);
- `@dadl/preset-site` — explicit preset including html, site, docs, and
  particle-wordmark plugins.

See [`docs-plugin.md`](docs-plugin.md) for the optional `docs` section (including
`source_root` for repository-relative Markdown bundles) and [`wordmark-plugin.md`](wordmark-plugin.md)
for the `particle_wordmark` component.

Enable it in a model with:

```yaml
version: 1
plugins:
  - "@dadl/preset-site"
application:
  id: my-site
  name: My Site
site:
  # ...
```

Without `@dadl/plugin-site`/`@dadl/preset-site`, declaring `site` fails with
`DADL_MISSING_CAPABILITY` at `site`.

## `site` section schema

Allowed keys: `title`, `lang` (default `en`), `base_path` (optional deployment URL
prefix), `head`, `pages` (required, non-empty), `routes` (required, non-empty),
`not_found` (optional declared page id), `assets` (optional). When `not_found` is set,
build renders that page to `<out>/404.html` (with the same head/body/component handling)
and includes `404.html` in the report; references to undeclared pages fail
`DADL_INVALID_SITE` at `site.not_found`.

`base_path` is a safe absolute URL prefix (for example `/dadl` or `/dadl/`, normalized
to `/dadl`); `/` or empty means no prefix. It only affects emitted URLs, not output file
paths: root-relative head stylesheet/script URLs and element `href`/`src` attributes
(including component head/body markup and `404.html`) are prefixed with the base path,
while external `http(s)`, protocol-relative `//...`, relative, and `#` URLs are left
unchanged. Invalid relative/traversal/query/wildcard/backslash values fail
`DADL_INVALID_SITE` at `site.base_path` before writes.

### `head`

- `meta`: sequence of mappings `{name?, property?, content}` (at least one of
  `name`/`property`; scalar `content`).
- `fonts`: sequence of mappings `{family, weights?, query?}`. When `query` is present
  it is used verbatim in `https://fonts.googleapis.com/css2?family=<query>&display=swap`;
  otherwise family spaces become `+` and weights become `:wght@...`. Fonts also emit
  Google Fonts preconnect links.
- `stylesheets`: sequence of non-empty hrefs.
- `scripts`: sequence of non-empty script `src` values (rendered deferred).

A charset meta tag is always emitted.

### Pages and HTML nodes

`pages` is a mapping of page ids (`^[a-z][a-z0-9_-]*$`) to `{title?, body}`. `body` is
a sequence of nodes, each either an HTML element or a plugin component:

- `element`: lowercase tag matching `^[a-z][a-z0-9-]*$`;
- `id`, `class`: optional non-empty strings;
- `attributes`: optional mapping of attribute names to scalar values;
- `text`: optional scalar text content;
- `children`: optional nested node sequence (nesting depth limit 64);
- `component`: lowercase component name (`^[a-z][a-z0-9_-]*$`) dispatched to enabled
  plugin renderers; optional `props` mapping is passed to the renderer (validated by
  the component plugin, e.g. `DADL_INVALID_WORDMARK`).

A node cannot declare both `element` and `component`; component nodes allow only
`component`/`props`. Unknown properties, nested attribute values, unknown components,
unsafe component asset paths, or tags outside the grammar fail with
`DADL_INVALID_SITE` at paths such as `site.pages.landing.body.0.element`. Component
renderers return markup, head HTML, and assets; the builder injects markup/head, dedupes
identical assets, rejects conflicting/unsafe asset paths, and renders all pages before
writing. Void HTML elements (`meta`, `link`, `img`, `br`, `input`, `hr`, etc.) render
without a closing tag.

### Routes and assets

`routes` is a sequence of `{path, page}`:

- `path` starts with `/`, has no `\\`, `?`, `#`, `*`, `..`, `.`, query, or wildcard
  segments; normalized paths must be unique;
- `page` references a declared page;
- output mapping: `/` → `index.html`; `/docs` or `/docs/` → `docs/index.html`.

`assets` is a sequence of `{path, content? | file?}` with exactly one of `content`
(inline UTF-8 string) or `file` (relative source path). Output/source paths must be
safe relative paths without leading `/`, backslashes, empty segments, or `..`.
Relative `file` assets resolve against the model file directory.

## Build command

```bash
cargo run -p dadl-cli -- build examples/site/dadl.yaml --out dist
cargo run -p dadl-cli -- build examples/site/dadl.yaml --out dist --format json
cargo run -p dadl-cli -- build examples/website/dadl.yaml --out dist-site --base-path /dadl
```

`--base-path <PATH>` overrides `site.base_path` for both site and docs generation in the
same build (`/` or empty disables the prefix); an invalid value fails before writing
output. Output pages/assets are still written relative to `<out>` (`index.html`,
`docs/...`, `assets/...`), so deploying `<out>` under a host path matching the base path
(for example GitHub project Pages `/dadl/`) preserves all links.

Human output: `Built site to <out> (N pages, M assets)`. JSON output:

```json
{
  "valid": true,
  "output": "dist",
  "pages": ["docs/index.html", "index.html"],
  "assets": ["app.js", "styles.css"]
}
```

Validation fails before any output is written when the model is invalid, the site
capability/section is missing, or file assets cannot be read. Generated HTML escapes
text/attribute values and is deterministic for the same model/assets. Arbitrary
CSS/JS/assets are supported through asset content/file entries. When `404.html` is
present, `dadl-runtime --web-dir <out>` serves it with HTTP 404 for unknown non-API
paths (otherwise the runtime keeps SPA fallback to `index.html`).

## Limitations / next steps

- Built-in components are limited to the particle wordmark (`@dadl/plugin-particle-wordmark`);
  additional components use the kernel component hook in plugins.
- Markdown documentation pages are generated by `@dadl/plugin-docs` (see
  [`docs-plugin.md`](docs-plugin.md)); dynamic routes, hydration framework, or Vite/Node
  external plugin loading are not implemented yet.
- `site` is plugin-owned metadata; it is validated by the plugin hook rather than stored
  in the normalized core `ApplicationModel`.
