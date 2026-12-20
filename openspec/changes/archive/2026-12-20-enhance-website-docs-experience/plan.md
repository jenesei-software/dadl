# Plan

## Approach

1. Add `src/meta.ts` + `seo-plugin.ts` and index.html base meta; wire App route
   metadata effect; emit static doc route HTML during Vite build.
2. Add `searchDocs` in `docs.ts` and docs sidebar search UI/CSS.
3. Add Mermaid renderer in `renderMarkdown`, `src/mermaid.ts` client runner, DocsPage
   effect, CSS; add `mermaid` dependency.
4. Add tests for search/meta/build-route/mermaid/fallback/UI; update README/roadmap.

## Affected files

- `apps/website/package.json`, `pnpm-lock.yaml`
- `apps/website/index.html`, `apps/website/vite.config.ts`, `apps/website/tsconfig.json`
- `apps/website/src/{meta.ts,seo-plugin.ts,docs.ts,App.tsx,DocsPage.tsx,styles.css}`
- `apps/website/src/{App.test.tsx,experience.test.ts?}`
- `README.md`, `docs/roadmap.md`

## Documentation impact

- `README.md`: website section notes docs search, Mermaid rendering, and route
  metadata/static route HTML output.
- `docs/roadmap.md`: mark X-04 complete with scope note.

## Decisions and alternatives

- Client-side search over bundled docs avoids a search index/service and works for
  static hosting.
- Lazy-loaded Mermaid keeps initial bundle small; fallback source preserves content if
  rendering fails.
- Build-time route HTML copying reuses SPA shell/assets and provides crawler/social
  metadata without a full SSR framework; full HTML SSR remains future.

## Compatibility, risks, rollback

- Additive features; existing routes/docs/parity remain. Mermaid adds a lazy chunk;
  build may warn on chunk size but succeeds.
- Rollback: remove search UI/helper, mermaid dependency/runner, meta/plugin and tests,
  restore docs.

## Verification

- `pnpm --dir apps/website test`, `build`, `parity`
- Inspect `dist/docs/index.html` and `dist/docs/runtime/index.html` metadata
- Rust fmt/clippy/tests with PostgreSQL env, web/studio tests/build, OpenSpec/SDD checks
