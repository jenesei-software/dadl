# Tasks

## 1. Implementation

- [x] 1.1 Parse `navTitle`/`nav_title` front matter in `crates/dadl-plugin-docs/src/docs.rs`, store it on rendered docs, and use it for sidebar navigation labels with title fallback while keeping page title/meta/search full; verification: plugin tests cover override, fallback, and unchanged metadata/H1/search.
- [x] 1.2 Parse `navTitle`/`nav_title` in `apps/website/src/docs.ts` and render concise labels in `DocsPage` sidebar while preserving full titles elsewhere; verification: website tests/parity pass.
- [x] 1.3 Add concise localized `navTitle` front matter to every `docs/en-US/*.md` and `docs/ru-RU/*.md` page without changing H1s; verification: docs build/parity shows concise sidebar labels in both locales.
- [x] 1.4 Extend `crates/dadl-plugin-docs/src/docs.rs` tests and `apps/website/src/{App.test.tsx,parity.test.tsx}` for navTitle semantics and matching static/React labels.

## 2. Documentation

- [x] 2.1 Document optional `navTitle`/`nav_title` front matter and sidebar-only behavior in `docs/en-US/docs-plugin.md` and `docs/ru-RU/docs-plugin.md`.
- [x] 2.2 Confirm generated roadmap/backlog pages remain current (`node scripts/backlog.mjs check`).

## 3. Verification

- [x] 3.1 Run `cargo fmt --all -- --check`, `cargo test -p dadl-plugin-docs`, `cargo clippy --workspace --all-targets -- -D warnings`, `pnpm --dir apps/website test`, `pnpm website:parity`, `pnpm --dir apps/website build`, and workspace tests as applicable.
- [x] 3.2 Run `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, `node scripts/sdd-state.mjs check`, and `node scripts/check-change-size.mjs`.
