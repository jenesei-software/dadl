# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Crate/plugin** -> decision: new workspace crate `dadl-plugin-docs` depending on `dadl-kernel`, `dadl-parser`, `dadl-model`, `serde`, `pulldown-cmark = "0.13"`; module exposes `@dadl/plugin-docs` manifest (sections `["docs"]`, requires `["@dadl/plugin-html","@dadl/plugin-site"]`, commands `["build"]`), `DocsPlugin` with `validate_section`, `register(&mut PluginRegistry)`, `build_docs(source, format, model_dir, out_dir)`, `DocsBuildReport`. Standard crate depends on it, registers docs plugin, preset-site manifest includes docs; registry lists 9 manifests.
- **Schema** -> decision: `docs` allowed keys `title` (non-empty string), `brand` (non-empty string default `DADL`), `base_path` (safe absolute non-root path default `/docs`, normalized no trailing slash), `sources` (required non-empty sequence of safe relative `.md` paths or final-segment `*` patterns; no `..`, leading `/`, backslash), `overview` (optional safe relative `.md` path), `stylesheets`/`scripts` (sequences of non-empty strings). Diagnostics code `DADL_INVALID_DOCS` under `docs...`.
- **Source resolution/build** -> decision: resolve relative to model dir (or cwd); read dir for patterns with single `*` in final segment matching prefix/suffix; only files ending `.md` (case-insensitive); dedupe/sort by relative `/` path; overview = explicit `overview` or README.md (case-insensitive) if matched else first sorted file; slug `overview` for overview doc, others lowercased file stem; duplicates/no matches/unmatched overview/read errors fail `DADL_INVALID_DOCS` before writing docs files. Build validates/renders all content into memory before writing docs pages/assets.
- **Markdown/layout** -> decision: pulldown-cmark GFM tables/strikethrough/tasklists/footnotes; headings extracted from source outside fenced code (H2/H3 with deduped slug ids matching website algorithm) and injected into rendered `<h2>/<h3>`; internal relative `.md` hrefs rewritten to `{base_path}/` overview or `{base_path}/{slug}/`, external http(s)/mailto get `target="_blank" rel="noopener noreferrer"`, anchors unchanged; standalone dark docs HTML with topbar brand (docs.brand/app), title (docs.title default `Documentation`), Landing link `/`, sidebar sorted overview first, article markdown-body, TOC aside, docs.css asset with website docs CSS ported; optional docs stylesheets/scripts linked.
- **CLI build integration** -> decision: `run_build` runs site build then docs build (docs returns empty report if no `docs` section); merge/sort/dedupe pages/assets for report output; if docs build errors emit diagnostics exit 1. Existing site build tests unchanged; add docs build tests in docs crate and CLI site_build_cli.
- **Tests/docs** -> decision: plugin/schema/build unit tests in docs crate; CLI build test with README.md+docs markdown asserting merged report/pages/assets/links/TOC; analyzer test docs hook valid/invalid/missing capability; docs new `docs/docs-plugin.md`, updates to `docs/site.md`, `docs/plugins.md`, `docs/language.md`, `docs/roadmap.md`, README; website tests/build.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Client-side docs search/versioning | Docs UX | Out of scope; static pages only | architect |
| SPA unknown-route fallback | Static 404 | Host-level 404 fallback; plugin generates pages only | architect |
| Custom docs theme | Branding | Dark CSS ported from website; stylesheets/scripts hooks available | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
