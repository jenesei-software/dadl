# Tasks

## 1. Implementation

- [x] 1.1 Set up `apps/website` workspace package/scripts/ignore and React/TS/Vite/Vitest scaffold; verification: `pnpm install` and initial build succeed.
- [x] 1.2 Implement landing particle-wordmark component matching prototype with reduced-motion/cleanup and docs navigation link; verification: landing tests pass.
- [x] 1.3 Implement bundled docs module, router, DocsPage sidebar/TOC/markdown rendering/link routing/not-found states; verification: docs component tests pass.
- [x] 1.4 Add website tests and production build verification; verification: `pnpm --dir apps/website test` and `build` pass.
- [x] 1.5 Run web-runtime/Studio test regression and CLI/help checks; verification: all pass.

## 2. Documentation

- [x] 2.1 Update README with website app usage (`website:dev/build/test`, docs URLs, static `--web-dir` serving).

## 3. Verification

- [x] 3.1 Run quality gate: website test/build, existing frontend tests, fmt/clippy if Rust untouched; verification: all exit `0`.
- [x] 3.2 Run `node scripts/check-change-size.mjs`, schema validation, OpenSpec strict validation, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
