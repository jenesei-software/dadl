## Goal

Fix the mobile documentation layout so phone-width screens open on readable article
content instead of a large wrapped sidebar, with a compact top bar, non-wrapping locale
switch, and an explicit Menu button/drawer for sidebar navigation.

## Context

On a ~390px viewport the docs top bar wraps EN-US/RU-RU and Landing awkwardly, and the
mobile CSS lays `.docs-sidebar nav` out as wrapping inline links inside a sticky panel,
pushing the article far below the fold. Both the static docs plugin output and the React
website docs share this layout.

## In scope / out of scope

### In scope

- Mobile docs top bar: compact brand/menu/locales/landing row, hide secondary title on
  narrow screens, keep locale links on one line.
- Mobile sidebar drawer behavior with a localized Menu toggle (`Menu`/`Меню`),
  `aria-expanded`/`aria-controls`, fixed overlay panel below the topbar, Escape/route
  change closing, vertical grouped link lists (no wrapping column/row collapse).
- Parity between `@dadl/plugin-docs` static HTML/CSS/JS and `apps/website` React
  DocsPage/styles; tests asserting mobile toggle markup/behavior.
- Docs/README notes for responsive docs navigation.

### Out of scope

- Redesigning desktop docs layout/theme; full-screen mobile search modal; changing docs
  content/navigation structure.

## Acceptance criteria

- [ ] At phone widths the article is visible without scrolling past sidebar links;
      topbar fits in one row with menu toggle, single-line EN-US/RU-RU switch, and landing
      action.
- [ ] Tapping Menu opens a full-height sidebar drawer with vertical grouped nav/search;
      tapping Menu again or pressing Escape closes it; navigating closes it in SPA.
- [ ] Static docs plugin pages and React website docs render the same mobile controls
      and CSS/JS behavior; parity and tests pass.
- [ ] Documentation updated for mobile docs navigation.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dadl-docs-plugin`: responsive mobile docs topbar/menu drawer markup, CSS and script.
- `dadl-website`: responsive React docs topbar/menu drawer and styles.

## Assumptions

- Breakpoint remains `max-width: 760px`; sidebar is a fixed drawer below the sticky
  topbar when open and hidden by default on phones; desktop layout unchanged.
- Menu label is built-in localized (`Menu`/`Меню`) alongside existing docs UI strings.
