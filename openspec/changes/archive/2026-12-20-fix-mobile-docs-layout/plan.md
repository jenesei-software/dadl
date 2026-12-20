# Plan

## Approach

Add localized menu UI label and markup (`button.docs-menu-toggle` with
`aria-controls="docs-sidebar"` / `aria-expanded`, `aside#docs-sidebar`) to both static
docs pages and React `DocsPage`. In docs CSS (plugin and website), add desktop
`display:none` for the toggle and mobile drawer rules under `max-width:760px`: hide
secondary title, keep topbar nowrap with compact language buttons, hide sidebar by
default, show fixed drawer with `.open`, force vertical `.docs-sidebar nav`, and avoid
horizontal wrapping. Static `docs.js` binds toggle/Escape; React uses `sidebarOpen`
state with Escape/route-locale effects and body class cleanup. Add tests + docs notes.

## Affected files and modules

- `crates/dadl-plugin-docs/src/docs.rs`: UI strings, toggle/sidebar markup, CSS/JS runtime,
  plugin tests.
- `apps/website/src/{docs.ts,DocsPage.tsx,styles.css,App.test.tsx,parity.test.tsx}`:
  localized label, toggle/state/Escape/route close, responsive CSS, tests.
- `README.md`, `docs/en-US/{README,docs-plugin}.md`, `docs/ru-RU/{README,docs-plugin}.md`:
  mobile docs navigation notes.

## Documentation impact

- Update `docs/en-US/docs-plugin.md` and `docs/ru-RU/docs-plugin.md` describing mobile
  Menu toggle/drawer behavior and localized label.
- Update `README.md` and locale README mirrors website/docs feature paragraph with
  mobile responsive navigation notes.

## Decisions and alternatives

- Drawer-as-fixed overlay instead of always-visible sidebar ensures article is visible
  immediately on phones and avoids huge first viewport; desktop unchanged.
- Use CSS class + aria attributes shared by static JS and React for parity and
  accessibility.

## Compatibility, risks, and rollback

- Existing desktop layout/tests remain unchanged; mobile-only CSS/markup additions.
  Static JS/React toggle behavior requires no external deps; rollback limited to docs
  UI/CSS/JS and docs notes.

## Open assumptions

- See `clarify.md`: 760px breakpoint, fixed drawer styling, localized Menu labels,
  close on toggle/Escape/route change.

## Verification

- `cargo test -p dadl-plugin-docs`, `pnpm --dir apps/website test`, `pnpm website:parity`,
  `pnpm --dir apps/website build`, `cargo fmt/clippy`/workspace tests as applicable,
  `node scripts/backlog.mjs check`, OpenSpec strict validate/archive, sdd-state/check-size.
