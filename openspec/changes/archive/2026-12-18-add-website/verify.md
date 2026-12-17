# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: apps/website/**, package.json, pnpm-lock.yaml, .gitignore, README.md

Planning fingerprint: `sha256:a276d1e6e81b378fed55f6cdba2d8eca72d190372ea976f13dbb4941ef6f83bc`

Implementation fingerprint: `sha256:6b7fb26bfe50053bcdad117ffe942f66487f0ba91d3fd2c483f7283a28da7ce0`

## Acceptance criteria

- [x] `/` renders the interactive DADL particle-wordmark landing matching the prototype behavior (with reduced-motion and cleanup) and links to docs - evidence: `apps/website/src/LandingPage.tsx` ports the prototype particle rasterization, physics, rings, palette, ResizeObserver/IntersectionObserver/font lifecycle, cleanup, and reduced-motion static path; `src/styles.css` matches stage/wordmark styling; tests assert the stage, wordmark, and `/docs` link and safe fallback when canvas context is unavailable.
- [x] `/docs` and `/docs/:slug` render bundled repository docs with sidebar, TOC, Markdown formatting, and internal doc link routing - evidence: `src/docs.ts` bundles `README.md` (`overview`) and `docs/*.md` raw imports, extracts titles/headings, renders through `marked`, rewrites relative `.md` links; `src/DocsPage.tsx` and `src/App.tsx` provide sidebar active state, TOC, History API routing, popstate, and not-found states; tests assert deep link `/docs/runtime`, internal link navigation, external link `target=_blank`, unknown docs/routes, and popstate.
- [x] `pnpm website:test` and `website:build` pass; `apps/website/dist` is static-SPA compatible with `dadl-runtime --web-dir` - evidence: website Vitest 10 passed; `pnpm --dir apps/website build` (`tsc --noEmit && vite build`) emitted `dist/index.html` + CSS/JS assets; manual run of `target/debug/dadl-runtime.exe --model examples/issue-tracker/dadl.yaml --database-url postgres://postgres:postgres@localhost:55432/dadl_test --bind 127.0.0.1:3105 --web-dir apps/website/dist` returned HTTP 200 with `id="root"` for both `/` and `/docs/runtime`.
- [x] Tests/docs/SDD checks pass - evidence: website 10, web-runtime 7, studio 4 frontend tests passed; README updated with website intro, docs list bullet, and `website:dev/test/build` plus `--web-dir` instructions; `node scripts/check-change-size.mjs`, OpenSpec change/all strict validation, schema validation, and `node scripts/sdd-state.mjs check` passed.

## OpenSpec scenarios

### dadl-website

- [x] Interactive DADL landing page / Landing renders interactive wordmark - evidence: landing test renders `DADL`, canvas, and `Docs` link safely with a null canvas context; `LandingPage.tsx` contains the full prototype canvas animation path for browsers with a 2D context and reduced-motion handling.
- [x] Interactive DADL landing page / Landing cleanup and navigation - evidence: `LandingPage.tsx` cleanup cancels the animation frame, disconnects observers, removes listeners, restores `body` overflow, and removes `is-drawn`; navigation test clicks Docs and asserts `/docs` route and documentation heading without reload.
- [x] Bundled Markdown documentation browser / Documentation renders with navigation and TOC - evidence: deep-link test at `/docs/runtime` asserts active sidebar link, Runtime H1, `On this page` TOC, and anchor entries; overview test asserts rendered Markdown links.
- [x] Bundled Markdown documentation browser / Markdown links route internally - evidence: overview test clicks the `/docs/language` Markdown link, asserts History route `/docs/language`, active sidebar state, and Language H1; helper test asserts `docs/language.md`, `../README.md`, and `./runtime.md#section` slug mapping.
- [x] Bundled Markdown documentation browser / Unknown route or doc is handled - evidence: unknown doc test asserts `Document not found` with `Back to documentation` link; unknown path test asserts `Page not found` with documentation/landing links.
- [x] Website workspace scripts and static hosting / Website builds and tests pass - evidence: root scripts `website:dev/build/test` added; `pnpm --dir apps/website test` 10 passed; `pnpm --dir apps/website build` emitted SPA dist.
- [x] Website workspace scripts and static hosting / Static hosting works through runtime - evidence: manual runtime static hosting check returned 200 with app root markup for `/` and `/docs/runtime`; existing Rust `web_hosting` tests cover SPA fallback.

## Checks

- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed (`dist/index.html`, CSS, JS)
- `pnpm --dir apps/web-runtime test`: 7 passed
- `pnpm --dir apps/studio test`: 4 passed
- Static hosting smoke check with `dadl-runtime --web-dir apps/website/dist`: `/` and `/docs/runtime` returned 200 with app root
- Rust untouched; cargo fmt/clippy/test not required by this change
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-website --type change --strict --no-interactive`: valid
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: 31 specs passed before archive
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. Canvas animation is exercised structurally in browser-capable code paths; jsdom tests cover safe fallback because jsdom has no 2D canvas implementation, as recorded in `clarify.md`.

## Residual gaps

- None for this change. Static SPA deployment/CDN setup, SSR/SEO, docs search/versioning, and browser E2E automation remain follow-ups.
