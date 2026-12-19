# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Site schema** -> decision: optional `site.not_found` non-empty page id string; parse in `SiteSpec`; validate page exists (`DADL_INVALID_SITE` at `site.not_found`). Build renders page via existing `render_page` with registry, collects component head/assets, writes `404.html` and includes it in sorted report pages; pre-write rendering remains intact. Duplicate output path check if collision.
- **Runtime hosting** -> decision: in `attach_web_dir`, if `web_dir/404.html` is a file use `ServeDir::new(web_dir).not_found_service(ServeFile::new(not_found_file))` (tower-http sets 404 status); otherwise keep `ServeDir::new(web_dir).fallback(ServeFile::new(index_file))`. API routes attached before fallback keep precedence.
- **Example website** -> decision: add `not_found` page with `main.not-found-page` h1 "Page not found", p id `not-found-message`, action links `/docs` and `/`; add `assets/site.js` head script updating title/message for `/docs/...` paths to "Document not found" with backtick path, matching `apps/website` copy; add `.not-found-page`/`.not-found-actions` styles to inline `site.css`; module `@dadl/preset-site`; report includes `404.html` and `assets/site.js`.
- **Tests** -> decision: site crate schema/build test for not_found + invalid reference; CLI website test asserts `404.html`, not-found content, site.js; runtime `web_hosting` tests for 404 status/content when 404.html exists and existing SPA fallback/API precedence.
- **Docs** -> decision: update docs/site.md (not_found schema/build), docs/devtools.md (build/404 report), docs/runtime.md (hosting 404/SPA), docs/wordmark-plugin.md example output, docs/roadmap.md checklist status, README if needed.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Docs full repository bundle parity | Example uses local docs | Separate follow-up | architect |
| Browser screenshot parity | Visual pixel comparison | DOM/style/asset assertions here; browser harness follow-up | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
