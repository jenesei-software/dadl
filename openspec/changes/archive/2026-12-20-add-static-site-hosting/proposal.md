## Why

The declarative website output is multi-page static HTML, but `dadl-runtime --web-dir`
currently falls back to `index.html` for every unknown path. Static hosts and the
runtime need a real `404.html` not-found response for generated sites while preserving
existing SPA fallback behavior.

## What Changes

- Add an optional `site.not_found` page reference to the site schema; the site builder
  renders that page to `404.html` (with component/head support and report entry).
- Update runtime static hosting: when `web_dir/404.html` exists, unknown non-API paths
  serve it with `404 Not Found`; otherwise keep SPA fallback to `index.html`.
- Update `examples/website/dadl.yaml` with a styled not-found page/script, docs/CSS
  additions, and parity assertions for the static 404 page and runtime hosting.
- Add tests and update docs/roadmap.

## Capabilities

- `dadl-site-html-plugin` (modified): `site.not_found` validation/build to `404.html`.
- `dadl-runtime-api` (modified): 404 fallback when `404.html` exists.

## Assumptions

- `site.not_found` is an optional declared page id; invalid references fail
  `DADL_INVALID_SITE` at `site.not_found`.
- `404.html` includes the site head/title and component assets; if both a route and
  not_found target `404.html` (not currently possible via route normalization) build
  fails on duplicate output.
- Existing SPA apps without `404.html` keep the current `index.html` fallback with 200.
