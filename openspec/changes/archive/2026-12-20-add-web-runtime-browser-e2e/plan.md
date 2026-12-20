# Plan

## Approach

1. Add Playwright dependency/config/scripts and fixture HTTP server for built SPA.
2. Write browser spec for refresh login, card/history, CSV download, sign out.
3. Run build + Playwright suite locally against system Chrome; update docs/roadmap.

## Affected files

- `apps/web-runtime/package.json`, `pnpm-lock.yaml`
- `apps/web-runtime/playwright.config.ts`
- `apps/web-runtime/e2e/fixture-server.mjs`, `e2e/web-runtime.spec.ts`
- `docs/web-runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/web-runtime.md`: browser E2E command, fixture server, Chrome channel note.
- `docs/roadmap.md`: R-04/X-05 browser E2E coverage done/notes.

## Decisions and alternatives

- Fixture server avoids Docker/Postgres in browser tests while exercising the actual
  built React bundle in real Chrome; backend integration remains covered by Rust
  workspace/PostgreSQL tests.
- System Chrome channel avoids Playwright browser downloads; override via env if needed.

## Compatibility, risks, rollback

- Dev-only dependency/scripts; no runtime bundle change.
- Risk: environments without Chrome need `PLAYWRIGHT_CHANNEL` or browser install.
- Rollback: remove e2e config/spec/fixture, dependency/script, docs notes.

## Verification

- `pnpm --dir apps/web-runtime e2e`
- `pnpm --dir apps/web-runtime test`, build; website test/build
- cargo fmt/clippy/workspace tests with PostgreSQL env
- OpenSpec/SDD checks after verify.md
