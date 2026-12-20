# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Search** -> decision: `searchDocs(query)` in `src/docs.ts` over docs title/headings/plain text; all whitespace terms case-insensitive; score title/heading/body occurrences; excerpt around first body match; optional matched heading anchor; UI input in docs sidebar labeled `Search documentation`, results list under input with links, clear button, no-results text; search doesn't alter sidebar/nav parity.
- **Mermaid** -> decision: add `mermaid` dependency; `renderMarkdown` uses custom marked renderer `code(token)` to emit `<div class="mermaid" data-mermaid-block="true">escaped source</div>` for lang mermaid; keep other code blocks as `<pre><code class="language-...">`; `src/mermaid.ts` exports `renderMermaidDiagrams(container, loader?)` lazy imports mermaid default, initialize `{startOnLoad:false, securityLevel:"strict", theme:"dark"}`, calls `run({nodes})`; sets `data-mermaid-state="rendered"` on success or `"error"` on failure and leaves text; DocsPage calls after links rewrite, cancels stale runs. Tests use injected loader to avoid real rendering.
- **SEO** -> decision: `src/meta.ts` exports `RouteMeta`, `documentMetaFor(doc?, kind)`, `applyDocumentMeta(meta)` (title, meta name=description, link rel=canonical, og:*, twitter:*), `injectMetaIntoHtml(html, meta)` regex replace/default tags; `seo-plugin.ts` Vite plugin closeBundle generates `dist/docs/index.html` and `dist/docs/<slug>/index.html` by reading README.md/docs/*.md, extracting title/description; App calls apply on route effect; index.html includes base default tags. Canonical uses `window.location.origin` + route path (strip trailing slash for docs route? keep `/docs/<slug>` canonical).
- **Docs/tests** -> decision: update README website section and roadmap X-04 complete; add tests for search, meta injection/route file generation, mermaid render/fallback, docs UI search and mermaid container; keep parity test passing.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Server-side rendered article HTML | Crawlers see SPA shell + meta only | Static route HTML gives per-route metadata/social previews; full content SSR remains future | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
