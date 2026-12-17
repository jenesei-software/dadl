## Goal

Add a DADL website application (`apps/website`) combining a landing page based on the
provided interactive DADL particle-wordmark HTML and a documentation browser that
renders the repository Markdown docs, with pnpm workspace scripts and static hosting
through `dadl-runtime --web-dir`.

## Context

The repository has a CLI, runtime, React web runtime, and Studio, but no public
landing/documentation site. The user supplied a standalone `dadl.html` prototype with
an interactive particle canvas wordmark. This change ports that landing into a new
React + TypeScript + Vite app under the existing pnpm workspace and adds `/docs`
routes that bundle and render `README.md` and `docs/*.md` with navigation and
markdown link rewriting.

## In scope / out of scope

### In scope

- New `apps/website` workspace app (React 19 + TypeScript + Vite + Vitest +
  Testing Library; `marked` for Markdown rendering).
- Landing route `/`:
  - full-viewport dark stage `#0e0f12`, Bricolage Grotesque 800 Google font load,
    particle-canvas `DADL` wordmark with text rasterization into grid particles,
    spring/virtual-pointer/click-explosion physics, click shockwave rings, velocity
    color buckets, `prefers-reduced-motion` static rendering, resize/lifecycle
    cleanup, matching provided prototype;
  - subtle top-right `Docs` link to `/docs`.
- Documentation routes `/docs` (default first/overview doc) and `/docs/:slug`:
  - bundle `README.md` and `docs/*.md` via Vite raw imports; deterministic doc list
    (Overview + docs sorted), titles from first H1/known mapping;
  - sidebar document navigation, main Markdown HTML render (`marked`), heading TOC
    and active/prev/next or search? keep sidebar + article + heading TOC;
  - rewrite relative Markdown links to internal doc routes (`docs/x.md`,
    `../docs/x.md`, `x.md`) handled by click interception/navigation; external links
    open in new tab; fallback for unknown slug/route to docs/landing or 404 message;
  - dark responsive documentation styling consistent with landing and readable code
    blocks/tables.
- Simple client-side router using History API (`/` and `/docs...`) with popstate
  support and link click handling; SPA fallback works via static hosting.
- Root scripts `website:dev`, `website:build`, `website:test`; `apps/website/dist`
  ignored in `.gitignore`; Vite dev server port (5175) and build.
- Tests: Vitest/Testing Library covering landing render + docs link, docs browser
  navigation/rendering, internal markdown link routing, unknown doc/route handling,
  reduced-motion/canvas fallback safety (jsdom canvas stub); production build check.
- Docs: README website usage/link update.

### Out of scope

- SSR/SSG/SEO meta generation, CMS, search indexing backend, versioned docs,
  authentication, analytics.
- Changing existing web-runtime/Studio apps.
- Hosting deployment/CDN setup beyond static dist compatible with `--web-dir`.

## Acceptance criteria

- [ ] `/` renders the interactive DADL particle-wordmark landing matching the
  prototype behavior (with reduced-motion and cleanup) and links to docs.
- [ ] `/docs` and `/docs/:slug` render bundled repository docs with sidebar, TOC,
  Markdown formatting, and internal doc link routing.
- [ ] `pnpm website:test` and `website:build` pass; `apps/website/dist` is static-SPA
  compatible with `dadl-runtime --web-dir`.
- [ ] Tests/docs/SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-website`: landing particle-wordmark experience, documentation browser, and
  website app build/hosting workflow.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- Landing visual/behavior is ported faithfully from the provided `dadl.html`; a
  subtle top-right Docs link is added for navigation while keeping the stage
  otherwise identical.
- Documentation content source is repository Markdown (`README.md`, `docs/*.md`)
  bundled at build time via Vite raw imports; no runtime filesystem dependency.
- Client routing uses pathname (`/`, `/docs`, `/docs/:slug`) and requires SPA fallback
  (Vite dev server and `dadl-runtime --web-dir` already provide this).
