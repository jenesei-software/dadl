# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: apps/website/{index.html,package.json,tsconfig.json,vite.config.ts,seo-plugin.ts}, apps/website/src/{meta.ts,docs.ts,mermaid.ts,App.tsx,DocsPage.tsx,styles.css,experience.test.tsx}, pnpm-lock.yaml, README.md, docs/roadmap.md

Planning fingerprint: `sha256:99cd11d61b229e3272a331f2bc472d1d25f0226869409f31f8d5ded39872b6b0`

Implementation fingerprint: `sha256:030631d4dca19c7c652230e36cb04c58c6b531a0b4273162875d2f387347690c`

## Acceptance criteria

- [x] Route metadata helpers/App wiring/base tags and Vite static route HTML plugin emit baked metadata - evidence: `experience.test.tsx` applies doc metadata (`Runtime — DADL`, og:type article, canonical), injects landing tags, and `writeStaticRoutePages` emits `docs/index.html` and `docs/runtime/index.html` with titles/OG/canonical; build output inspected with `dist/docs/runtime/index.html` metadata.
- [x] Docs search helper/UI/CSS with ranked results, excerpts, navigation, clear, no-results - evidence: `searchDocs("shared rate limit")` ranks runtime with rate excerpt and unknown/blank queries return empty; sidebar search test types query, clicks result to `/docs/runtime` with active sidebar state, and sees no-results feedback.
- [x] Mermaid markdown transform + lazy renderer/fallback + UI effect - evidence: `renderMarkdown` emits `.mermaid` container for mermaid fence while preserving json code/toc; `renderMermaidDiagrams` tests injected loader success (`rendered`, svg) and loader failure (`error`, source text preserved).
- [x] README website docs and roadmap X-04 updated - evidence: docs match implemented search/Mermaid/metadata behavior and scope note.

## OpenSpec scenarios

### dadl-website

- [x] Route SEO, Open Graph, and social preview metadata / Route metadata updates and static route pages are emitted - evidence: `experience.test.tsx` metadata injection, static route generation, and App route metadata tests passed; `pnpm --dir apps/website build` emitted `dist/docs/index.html` and `dist/docs/<slug>/index.html`.
- [x] Bundled documentation search / Search finds and navigates to matching docs - evidence: `searchDocs` and sidebar search UI tests passed.
- [x] Mermaid diagram rendering / Mermaid blocks render or fall back safely - evidence: mermaid transform/lazy renderer/fallback tests passed.

## Checks

- `pnpm --dir apps/website test`: 3 files, 20 tests passed
- `pnpm --dir apps/website build`: passed (emits static route metadata pages)
- `pnpm website:parity`: 3 tests passed
- `pnpm --dir apps/web-runtime test` / `build`: 10 passed / passed
- `pnpm --dir apps/studio test` / `build`: 4 passed / passed
- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- Static route HTML reuses the Vite SPA shell with baked metadata rather than full server-rendered article HTML; per-route runtime metadata is applied by the SPA.

## Residual gaps

- Full article HTML SSR/prerender, declarative DADL site plugin support for search/Mermaid/route metadata, and absolute site origin configuration via `DADL_SITE_URL` in CI deployment are optional follow-ups.
