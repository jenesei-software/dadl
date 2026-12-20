# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: apps/website/src/App.test.tsx, apps/website/src/DocsPage.tsx, apps/website/src/docs.ts, apps/website/src/parity.test.tsx, crates/dadl-cli/tests/site_build_cli.rs, crates/dadl-plugin-docs/src/docs.rs, docs/en-US/*.md, docs/ru-RU/*.md, scripts/backlog.mjs, scripts/backlog.test.mjs

Planning fingerprint: `sha256:d71b4e5b132793ca45d80f4a8db89948d5948a6e72a472c6d08a25c190a4486d`

Implementation fingerprint: `sha256:86fa15649e8c1cb2b18034a7e88669e3702a3f5b6e32cdb85b38a2ba9e4a3869`

## Acceptance criteria

- [x] Docs Markdown front matter supports `navTitle`/`nav_title`; sidebar entries use it when present and fall back to the document title otherwise, without altering page titles/meta/H1/search titles - evidence: `crates/dadl-plugin-docs/src/docs.rs` parses both aliases and `RenderedDoc::nav_label()` feeds `NavEntryView`; plugin localized test asserts sidebar shows `Language`/`Язык` while page `<title>`/H1 and search entry still use `Language Reference`/`Справочник языка`; fallback asserted via overview `DADL Overview`/`Обзор DADL`.
- [x] Every English and Russian docs page carries a concise localized `navTitle`; the sidebar menu lists readable labels (for example `Overview`, `Language reference`, `Runtime API`, `Обзор`, `Справочник языка`) on both static pages and React app - evidence: front matter added to all 17 docs files per locale; `App.test.tsx` asserts concise labels in English and Russian sidebars; `site_build_cli` asserts generated static sidebars use `Language reference`/`Обзор`; `backlog.mjs` emits roadmap front matter and generated roadmaps are current.
- [x] Static docs plugin tests, React website tests, and parity tests cover `navTitle` rendering and concise labels; docs documentation describes the new field - evidence: `cargo test --workspace`, `pnpm --dir apps/website test`, `pnpm website:parity` pass; `docs/en-US/docs-plugin.md` and `docs/ru-RU/docs-plugin.md` document `navTitle`/`nav_title` sidebar-only semantics.

## OpenSpec scenarios

### dadl-docs-plugin

- [x] Concise docs navigation labels / navTitle overrides only the sidebar label - evidence: plugin test fixture `navTitle: Language` and `nav_title: Язык`; asserts sidebar label, preserved full H1/title/search title.
- [x] Concise docs navigation labels / Missing navTitle falls back to document title - evidence: overview pages without `navTitle` assert `DADL Overview`/`Обзор DADL` sidebar labels.

### dadl-website

- [x] Localized website docs navigation labels / Website sidebar uses localized concise labels - evidence: `docs.ts` parses `navTitle`, `DocsPage` renders `entry.navTitle`, `App.test.tsx` asserts `Overview`/`Language reference` and `Обзор`/`Справочник языка` while H1 keeps full title.
- [x] Localized website docs navigation labels / Static and React navigation labels match - evidence: `parity.test.tsx` compares generated static sidebar labels against `navTitle` for every page and locale and passes.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/website test`: 28 passed
- `pnpm website:parity`: 4 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/backlog.mjs check`: passed (31 items)
- `node --test scripts/backlog.test.mjs`: 3 passed
- `node scripts/check-change-size.mjs`: passed (2 capabilities, 4 scenarios)
- `node scripts/sdd-state.mjs check`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed

## Specification deviations

- None.

## Residual gaps

- Labels are configured per Markdown document via front matter; per-navigation-item labels in the model config remain a possible future enhancement.
