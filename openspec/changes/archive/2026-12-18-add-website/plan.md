# Plan

## Approach

1. **Workspace setup**:
   - root `package.json` scripts `website:dev`, `website:build`, `website:test`;
   - `.gitignore` add `/apps/website/dist/`;
   - `apps/website` package (`@dadl/website`): react/react-dom, marked; dev deps
     vite/plugin-react/typescript/vitest/jsdom/testing-library/jest-dom/user-event/
     types; `tsconfig.json`, `vite.config.ts` (react plugin, port 5175, Vitest jsdom
     setup), `index.html` with Bricolage Grotesque Google font links, title, root +
     `src/main.tsx`.
2. **Landing**:
   - `src/LandingPage.tsx` + `src/wordmark.ts` (or in component effect) porting
     `dadl.html` script: particle grid from hidden canvas text measurement, velocity
     buckets/colors `['#F3F2EE','#7CC2F5','#0C8CE9','#9747FF','#FFD66B']`, scatter,
     tick physics with virtual Lissajous pointer and click forces/rings, resize/fonts
     ready/IntersectionObserver/ResizeObserver, reduced-motion static path, cleanup;
   - subtle top-right docs link; CSS in `src/styles.css` for stage/canvas/wordmark.
3. **Docs browser & routing**:
   - `src/docs.ts`: `import.meta.glob('../../../README.md', { query:'?raw',
     import:'default', eager:true })` plus `../../../docs/*.md`; build entries
     `{slug,title,source,path}` with `overview` for README; simple heading extractor
     for TOC (skip fenced code blocks, H2/H3); internal link resolver.
   - `src/markdown.ts` or docs.ts use `marked.parse` with gfm; renderer for headings
     adding ids? Implement slug heading post-processing or marked custom renderer;
     rewrite relative `.md` links in click handler in `DocsPage`.
   - `src/App.tsx`: router state from `location.pathname`, `navigate(to)` using
     `history.pushState` + popstate listener, intercept same-origin anchor clicks;
     routes `/` Landing, `/docs` and `/docs/:slug` Docs, unknown NotFound with links.
   - `src/DocsPage.tsx`: sidebar doc list, article HTML with click handler resolving
     relative `.md` links to slugs, external links target blank; TOC list anchor
     links; responsive layout.
4. **Tests** (`src/App.test.tsx`, setup stub canvas):
   - landing render (`DADL`, Docs link), click Docs opens docs page, canvas context
     null safe;
   - direct route `/docs/runtime` renders Runtime doc, sidebar active/TOC;
   - docs internal link navigation: navigate to doc overview/language via markdown
     link injection? Test click on an existing link from rendered doc (e.g. runtime
     doc `language.md` link or overview `docs/runtime.md`) and assert route/article;
   - unknown slug `/docs/nope` and unknown path show not-found;
   - popstate/back navigation works.
5. **Docs**:
   - README site section with `pnpm website:dev` (http://127.0.0.1:5175),
     `pnpm --dir apps/website build`, serve via `dadl-runtime --web-dir
     apps/website/dist`, docs routes; update docs list maybe mention website app.

## Affected files and modules

- `package.json`, `.gitignore`
- `apps/website/**`
- `pnpm-lock.yaml`
- `README.md`

## Documentation impact

- `README.md`: website landing/docs app usage, dev/build/static hosting commands.

## Decisions and alternatives

- **Port prototype into React component** -> reuses Vite/TS workspace and integrates
  docs routing; avoids iframe/duplicate static html.
- **Bundled raw Markdown + marked** -> docs stay single-source in repository; static
  build works without runtime file serving.
- **Lightweight history router** -> only 2 route families; avoids adding router dep.
- **Minor Docs link on landing** -> preserves visual while making docs discoverable.

## Compatibility, risks, and rollback

- **Compatibility:** new app/scripts additive; existing apps unchanged; static
  hosting already supports SPA fallback.
- **Risk: canvas/font timing in tests/browsers** -> guard missing canvas/context and
  font load; jsdom stub context null; landing still renders markup.
- **Risk: docs link failures** -> internal `.md` links resolved by basename slug;
  unknown handled; tests cover.
- **Risk: bundle size from raw docs** -> docs are small; acceptable for static site.
- **Rollback:** remove `apps/website`, scripts, ignore entry, README section; lockfile
  update reverted.

## Open assumptions

- `clarify.md` records fidelity, routing, bundling, styling, scripts, tests, docs.

## Verification

- `pnpm install`
- `pnpm --dir apps/website test`
- `pnpm --dir apps/website build`
- `pnpm --dir apps/web-runtime test`; `pnpm --dir apps/studio test` (regression)
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
