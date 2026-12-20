# Tasks

## 1. Implementation

- [x] 1.1 Extend `crates/dadl-plugin-docs/src/docs.rs` config parsing/validation with optional ordered `locales` (code/label/lang/title/sources/overview/navigation) while preserving legacy top-level sources/overview behavior; verification: unit tests for valid/invalid locale configs and legacy compat.
- [x] 1.2 Implement localized docs rendering: locale-prefixed paths, grouped/top-level navigation, language switch/fallback, localized HTML lang/labels/meta, locale-aware `.md` link rewriting, optional front-matter title/description, callout and Mermaid markup, generated `docs.js` search/Mermaid script/index; verification: docs plugin tests assert HTML paths/chrome/search/links and no writes on errors.
- [x] 1.3 Update `examples/website/dadl.yaml` with English/Russian locales, overviews, and grouped navigation matching the website; verification: `cargo run -p dadl-cli -- build examples/website/dadl.yaml --out <tmp>` succeeds and emits both locale pages/assets.
- [x] 1.4 Update `apps/website/src/docs.ts`, `App.tsx`, `DocsPage.tsx`, `meta.ts`, `styles.css`, and `seo-plugin.ts` for bilingual routes, grouped sidebar, locale-scoped search, language switch, callouts/Mermaid, and localized static metadata/pages; verification: website tests/build include accepted/routing/search/metadata cases.
- [x] 1.5 Add/extend `apps/website/src` tests (`App.test.tsx`, `experience.test.tsx`, `parity.test.tsx`) for bilingual docs behavior and static/React parity across locales; verification: `pnpm --dir apps/website test` and `pnpm website:parity`.
- [x] 1.6 Create symmetric English/Russian mirrored documentation content (`docs/en-US/README.md`, `docs/en-US/*.md`, `docs/ru-RU/README.md`, `docs/ru-RU/*.md` with matching slugs, including concept pages) and verify all English docs slugs have Russian counterparts; verification: file/slug parity script or test passes.
- [x] 1.7 Update `docs/roadmap.md` (and Russian mirror) with remaining X-01 follow-ups (cross-file imports, stdio JSON-RPC LSP server, expression/workflow stepping debugger) and current status; verification: roadmap/backlog inspection/presence test.

## 2. Documentation

- [x] 2.1 Update `README.md` docs/website instructions for bilingual routes, grouped navigation, language switch, static route generation, and `dist-site` output; verification: inspect README sections updated.
- [x] 2.2 Update `docs/en-US/docs-plugin.md` and `docs/ru-RU/docs-plugin.md` for `locales`/`navigation`, localized outputs, front matter, callouts, Mermaid, search script, and legacy compatibility; verification: docs plugin tests align and docs describe current behavior.
- [x] 2.3 Ensure roadmap/backlog and both locale docs bundles are included in the documentation updates; verification: `docs/en-US/roadmap.md` + `docs/ru-RU/roadmap.md` and all mirrored pages exist.

## 3. Verification

- [x] 3.1 Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p dadl-plugin-docs`, relevant CLI site tests, `pnpm --dir apps/website test`, `pnpm --dir apps/website build`, and `pnpm website:parity`; verification: commands exit successfully.
- [x] 3.2 Run `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, `node scripts/sdd-state.mjs check`, and `node scripts/check-change-size.mjs`; verification: all pass.
