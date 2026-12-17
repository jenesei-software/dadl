# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **App location/stack** -> decision: `apps/website` in existing pnpm workspace; React 19 + TypeScript + Vite + Vitest/Testing Library; `marked` for Markdown rendering; port 5175 in Vite dev.
- **Landing fidelity** -> decision: port supplied `dadl.html` particle stage into `WordmarkStage.tsx` with same constants/palette/physics/rasterization/reduced-motion/IntersectionObserver/ResizeObserver/pointer/click behavior and Google font link; add a subtle top-right `Docs` link to `/docs`; keep stage otherwise identical.
- **Routing** -> decision: lightweight History API client router (`/`, `/docs`, `/docs/:slug`) with popstate + link interception; Vite history fallback and runtime `--web-dir` SPA fallback handle deep links; unknown paths show not-found view.
- **Docs bundling** -> decision: Vite `import.meta.glob` raw imports of repo `README.md` and `docs/*.md` via relative paths; deterministic list (Overview + docs sorted by slug), title from first H1 fallback slug, `marked.parse` output rendered into article; extract H2/H3 headings from markdown (outside fences) for TOC anchor links; sanitized/trusted repository content.
- **Link rewriting** -> decision: article click handler intercepts relative `.md` anchors, resolves basename to doc slug (`README` -> overview), pushes history route; external http(s) links open new tab (`target=_blank` rel=noopener); in-page `#` anchors scroll within article.
- **Styling** -> decision: landing CSS matches prototype colors/font/stage; docs layout dark theme with sidebar, responsive article typography, tables, code blocks, TOC; mobile collapses sidebar/TOC.
- **Scripts/hosting** -> decision: root package scripts `website:dev/build/test`; `.gitignore` add `/apps/website/dist/`; static hosting via existing `--web-dir` (already tested generic SPA fallback).
- **Tests** -> decision: jsdom tests stub canvas getContext; cover landing render + docs link/navigation, docs sidebar/TOC/render, internal markdown link click navigation, unknown slug/route not-found, popstate or direct `/docs/runtime` initial route; build check; no extra browser E2E.
- **Docs** -> decision: README adds website usage/docs hosting commands and `docs/website` not created (website lists existing docs + README).

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| SSR/SEO | Crawlers/social previews | Static SPA only for now | architect |
| Docs search/versioning | Large docs | Sidebar navigation only | architect |
| Real deployment/CDN | Hosting | Provide dist + --web-dir instructions | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
