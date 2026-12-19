# Declarative Site Plugin

Status: implemented static-site foundation (`add-site-html-plugin`), components/docs
plugins are follow-ups.

The site plugin package (`crates/dadl-plugin-site`) provides:

- `@dadl/plugin-html` — HTML element/asset primitives (`html.element`, `html.asset`);
- `@dadl/plugin-site` — root `site` section and static build capability (requires
  `@dadl/plugin-html`);
- `@dadl/preset-site` — explicit preset including both plugins.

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

Allowed keys: `title`, `lang` (default `en`), `head`, `pages` (required, non-empty),
`routes` (required, non-empty), `assets` (optional).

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
a sequence of HTML nodes:

- `element` (required): lowercase tag matching `^[a-z][a-z0-9-]*$`;
- `id`, `class`: optional non-empty strings;
- `attributes`: optional mapping of attribute names to scalar values;
- `text`: optional scalar text content;
- `children`: optional nested node sequence (nesting depth limit 64).

Unknown properties, nested attribute values, or tags outside the grammar fail with
`DADL_INVALID_SITE` at paths such as `site.pages.landing.body.0.element`. Void HTML
elements (`meta`, `link`, `img`, `br`, `input`, `hr`, etc.) render without a closing
tag.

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
```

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
CSS/JS/assets are supported through asset content/file entries.

## Limitations / next steps

- Only HTML element nodes are supported; plugin component nodes (for example the
  particle wordmark and docs browser) are added by subsequent site/component plugins.
- No dynamic routes, Markdown collection rendering, hydration framework, or Vite/Node
  external plugin loading yet.
- `site` is plugin-owned metadata; it is validated by the plugin hook rather than stored
  in the normalized core `ApplicationModel`.
