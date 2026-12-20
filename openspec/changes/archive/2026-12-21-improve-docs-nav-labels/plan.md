# Plan

## Approach

Extend docs front matter parsing with `navTitle`/`nav_title` in both
`crates/dadl-plugin-docs/src/docs.rs` and `apps/website/src/docs.ts`. Store the value
on rendered docs/entries, use it when constructing sidebar `NavEntryView` labels and
React sidebar link text, and keep page titles/meta/search unchanged. Add concise
front matter labels to all `docs/en-US/*.md` and `docs/ru-RU/*.md` files. Extend plugin
and website/parity tests and document the field.

## Affected files and modules

- `crates/dadl-plugin-docs/src/docs.rs`: `FrontMatter`, front matter parser,
  `RenderedDoc`/`NavEntryView` label selection, tests.
- `apps/website/src/{docs.ts,DocsPage.tsx,App.test.tsx,parity.test.tsx}`: parse
  `navTitle`, expose `navTitle` on entries, render it in sidebar, tests/parity.
- `docs/en-US/*.md`, `docs/ru-RU/*.md`: concise localized `navTitle` front matter.
- `docs/en-US/docs-plugin.md`, `docs/ru-RU/docs-plugin.md`: document `navTitle`.

## Documentation impact

- Update `docs/en-US/docs-plugin.md` and `docs/ru-RU/docs-plugin.md` front matter
  documentation to include `navTitle`/`nav_title` navigation labels.
- Bundled docs pages gain front matter `navTitle` values (also visible in docs parity).

## Decisions and alternatives

- Front matter `navTitle` is per-document and works for both static docs plugin and
  React browser without changing model navigation schema or hardcoded React nav groups.
- Keep full titles in search results/meta so navigation stays concise without reducing
  page clarity.

## Compatibility, risks, and rollback

- Existing docs without `navTitle` behave identically; `title`/`seoTitle` semantics are
  unchanged. Front matter is stripped from rendered article bodies as before.
  Rollback is limited to label parsing/tests/docs front matter.

## Open assumptions

- See `clarify.md`: aliases `navTitle`/`nav_title`, navigation-only scope, title
  fallback, concise localized labels.

## Verification

- `cargo test -p dadl-plugin-docs`, `pnpm --dir apps/website test`,
  `pnpm website:parity`, `pnpm --dir apps/website build`, `cargo fmt/clippy` and
  workspace tests as applicable, `node scripts/backlog.mjs check`, OpenSpec strict
  validate/archive, sdd-state/check-size.
