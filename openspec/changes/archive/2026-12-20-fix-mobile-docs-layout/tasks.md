# Tasks

## 1. Implementation

- [x] 1.1 Add `Menu`/`Меню` UI strings, `button.docs-menu-toggle` + `aside#docs-sidebar`, mobile topbar/drawer CSS, and toggle/Escape script handling to `crates/dadl-plugin-docs/src/docs.rs`; verification: plugin tests assert markup/CSS/script and desktop behavior remains.
- [x] 1.2 Add `menu` label, sidebar open state/toggle button/aria/id, Escape and route/locale close behavior, and matching responsive CSS to `apps/website/src/{docs.ts,DocsPage.tsx,styles.css}`; verification: website tests/build/parity pass.
- [x] 1.3 Extend `apps/website/src/{App.test.tsx,parity.test.tsx}` and plugin tests to cover mobile toggle/aria/open-close and shared static/React controls/styles; verification: test suites pass.
- [x] 1.4 Update `docs/en-US/{docs-plugin,README}.md`, `docs/ru-RU/{docs-plugin,README}.md`, and root `README.md` with responsive mobile docs navigation notes; verification: docs render/parity.

## 2. Documentation

- [x] 2.1 Document mobile Menu toggle/drawer behavior in docs plugin docs and README mirrors.
- [x] 2.2 Confirm generated roadmap/backlog pages remain current (`node scripts/backlog.mjs check`).

## 3. Verification

- [x] 3.1 Run `cargo fmt --all -- --check`, `cargo test -p dadl-plugin-docs`, `pnpm --dir apps/website test`, `pnpm website:parity`, `pnpm --dir apps/website build`, and workspace checks as applicable.
- [x] 3.2 Run `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, `node scripts/sdd-state.mjs check`, and `node scripts/check-change-size.mjs`.
