# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: README.md, apps/website/src/App.test.tsx, apps/website/src/DocsPage.tsx, apps/website/src/docs.ts, apps/website/src/parity.test.tsx, apps/website/src/styles.css, crates/dadl-plugin-docs/src/docs.rs, docs/en-US/README.md, docs/en-US/docs-plugin.md, docs/ru-RU/README.md, docs/ru-RU/docs-plugin.md

Planning fingerprint: `sha256:3b49e9530b739c7f3eb748d3d2ac5a85163289627ab4d174238a438294e49e2d`

Implementation fingerprint: `sha256:22fadb5a8afeda5d572c8122fa16eee4a8666e990f5605b806ce8fe6f54ef072`

## Acceptance criteria

- [x] At phone widths the article is visible without scrolling past sidebar links; topbar fits in one row with menu toggle, single-line EN-US/RU-RU switch, and landing action - evidence: `@media (max-width: 760px)` hides `.docs-sidebar` by default (`display:none`), hides `.docs-topbar-title`, keeps `.docs-topbar` nowrap with compact controls and `white-space:nowrap` on locale/landing actions; `.docs-sidebar.open` is the only visible drawer state in both plugin and website CSS.
- [x] Tapping Menu opens a full-height sidebar drawer with vertical grouped nav/search; tapping Menu again or pressing Escape closes it; navigating closes it in SPA - evidence: plugin `docs.js` toggles `.open`/`aria-expanded`/body scroll lock and closes on Escape; React `DocsPage` toggle/state, Escape listener, and route/locale effect close the drawer; `App.test.tsx` mobile drawer test covers open, Escape, and navigation close; plugin test asserts script/CSS/markup markers.
- [x] Static docs plugin pages and React website docs render the same mobile controls and CSS/JS behavior; parity and tests pass - evidence: `cargo test -p dadl-plugin-docs` (9 passed), `pnpm --dir apps/website test` (27 passed), `pnpm website:parity` (4 passed) including shared `.docs-topbar button.docs-menu-toggle`, `.docs-locales`, `.docs-locale`, `.docs-sidebar.open` declarations and static Menu toggle/sidebar markup per locale.
- [x] Documentation updated for mobile docs navigation - evidence: `docs/en-US/docs-plugin.md`, `docs/ru-RU/docs-plugin.md`, `README.md`, `docs/en-US/README.md`, `docs/ru-RU/README.md` describe compact mobile topbar, localized Menu/Меню drawer, Escape/navigation close, and unchanged desktop layout.

## OpenSpec scenarios

### dadl-docs-plugin

- [x] Responsive mobile docs navigation / Mobile docs page starts with article content visible - evidence: mobile CSS hides sidebar by default and hides the secondary title; single-row topbar and compact nowrap locale/landing styles; tested in `builds_localized_docs_with_navigation_search_and_enhancements` and parity.
- [x] Responsive mobile docs navigation / Mobile menu toggle opens and closes drawer - evidence: static HTML button `docs-menu-toggle` with `aria-controls="docs-sidebar"`/`aria-expanded="false"`, `aside#docs-sidebar`; `docs.js` toggles `.open`, aria, body scroll lock and Escape close; plugin test asserts markup/CSS/JS and Russian `Меню` label.

### dadl-website

- [x] Responsive mobile website docs navigation / Mobile toggle and navigation close drawer - evidence: `App.test.tsx` verifies Menu button aria contract, drawer `.open` + body class, Escape close, and route-link navigation close; Russian docs test verifies `Меню`.
- [x] Responsive mobile website docs navigation / Mobile static and React docs controls match - evidence: `parity.test.tsx` verifies static Menu toggle/sidebar contract for every English/Russian page and compares shared responsive CSS declarations between prototype and generated docs styles.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `cargo test -p dadl-plugin-docs`: 9 passed
- `pnpm --dir apps/website test`: 27 passed
- `pnpm website:parity`: 4 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/backlog.mjs check`: passed (31 items)
- `node scripts/check-change-size.mjs`: passed (1 capability, 2 scenarios)
- `node scripts/sdd-state.mjs check`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed

## Specification deviations

- None.

## Residual gaps

- Mobile drawer behavior is verified by DOM/unit/CSS parity tests rather than pixel screenshots; visual tuning at unusual viewport widths remains manual.
