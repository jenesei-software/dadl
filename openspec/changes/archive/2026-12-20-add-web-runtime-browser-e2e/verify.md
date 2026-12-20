# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: apps/web-runtime/package.json, apps/web-runtime/playwright.config.ts, apps/web-runtime/e2e/**, apps/web-runtime/vite.config.ts, pnpm-lock.yaml, .gitignore, docs/web-runtime.md, docs/roadmap.md

Planning fingerprint: `sha256:4bdd3e16664c17d0264c457667d23dd9378488d87cd97e9d22e378a0bc1a8b69`

Implementation fingerprint: `sha256:28a3b9367731257c5d60b93fb04731e3c09ab7d1cfde14305960772da74b24c1`

## Acceptance criteria

- [x] Playwright config/dependency/scripts and deterministic fixture API serving built SPA - evidence: `pnpm --dir apps/web-runtime e2e` builds dist (vite 22 modules) and runs Playwright webServer fixture on 127.0.0.1:4173.
- [x] Browser spec exercises refresh login/localStorage, table/card, History panel, CSV download, sign out - evidence: `1 passed (4.5s)` on first run and `1 passed (3.7s)` in final verification; download filename `issue-issue-1-history.csv` asserted; localStorage/input clearing asserted.
- [x] Unit tests still pass with e2e excluded from Vitest - evidence: `pnpm --dir apps/web-runtime test` 10 passed; build passed; website 13 passed/build passed; cargo workspace checks passed.

## OpenSpec scenarios

### dadl-web-runtime

- [x] Browser E2E coverage / E2E auth, history export, and sign-out flow - evidence: Playwright `refresh login, history panel, CSV export, and sign out` passed against built bundle + fixture server.

## Checks

- `pnpm --dir apps/web-runtime e2e`: passed (1 test)
- `pnpm --dir apps/web-runtime test`: 10 passed
- `pnpm --dir apps/web-runtime build`: passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-web-runtime-browser-e2e --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after archive

## Specification deviations

- E2E uses a deterministic fixture API rather than live PostgreSQL runtime; backend integration remains covered by Rust workspace/PostgreSQL tests. Playwright defaults to system Chrome channel for environments without downloaded browsers.

## Residual gaps

- CI workflow wiring for browser E2E and live-backend browser E2E remain optional follow-ups.
