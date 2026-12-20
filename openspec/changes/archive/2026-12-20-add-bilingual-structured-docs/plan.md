# Plan

## Approach

Extend `@dadl/plugin-docs` with an optional ordered `locales` collection while keeping
the existing single-language `sources`/`overview` path as a synthesized default locale.
Each locale resolves its own sources/overview, optional grouped navigation, metadata,
and outputs to the default base path or `{base_path}/{code}`. Refactor the docs
pipeline to prepare all pages/diagnostics before writing, generate localized HTML
chrome/sidebar/language switch/search UI, front matter extraction, callout/Mermaid
markup, and one generated `{base_path}/docs.js` asset with embedded locale search
indexes and a Mermaid lazy-loader fallback.

Mirror the same content model in `apps/website`: parse both English and Russian
bundled sources, define locale metadata/grouped navigation in `src/docs.ts`, add
locale-aware route parsing, links, search, sidebar, language switch, and localized
metadata. Extend `seo-plugin.ts` to emit static route HTML for both locales. Add
symmetric locale docs bundles under `docs/en-US/` and `docs/ru-RU/` (each including
README overview, all docs pages, roadmap backlog entries, and English/Russian concept
pages with matching slugs).
Update the example website model configuration with both locales/navigation, extend
parity and unit tests, and update docs/README/roadmap.

## Affected files and modules

- `crates/dadl-plugin-docs/src/docs.rs`: locale/navigation/front-matter config parsing
  and validation, localized rendering, search/Mermaid/callout assets, tests.
- `examples/website/dadl.yaml`: localized docs config and grouped navigation.
- `apps/website/src/docs.ts`: bilingual doc registry, grouping, locale search/link
  helpers, front matter/callout/Mermaid rendering support.
- `apps/website/src/App.tsx`, `DocsPage.tsx`, `meta.ts`, `styles.css`: locale routes,
  grouped sidebar, language switch, localized UI/meta, callout/nav/search styling.
- `apps/website/seo-plugin.ts`: localized static route metadata for `/docs/ru-RU/**`.
- `apps/website/src/{App.test.tsx,experience.test.tsx,parity.test.tsx}`: bilingual
  behavior/metadata/parity coverage.
- `docs/en-US/README.md`, `docs/en-US/*.md`, `docs/ru-RU/README.md`, `docs/ru-RU/*.md`:
  symmetric English/Russian mirrored documentation content; roadmap and docs-plugin
  pages updated in both bundles.
- `README.md`: document localized docs config, routes, content mirrors, and examples.

## Documentation impact

- Update `README.md` website/docs sections to describe bilingual `/docs` + `/docs/ru-RU`
  routes, grouped navigation, language switch, search, and static builds.
- Update `docs/docs-plugin.md` with the `locales`/`navigation` schema, localized output
  paths, front matter, callouts, Mermaid, search asset, and compatibility notes.
- Maintain symmetric `docs/en-US/` and `docs/ru-RU/` bundles for every bundled docs
  page (including README overview, `docs-plugin.md`, `roadmap.md`, and `concept.md`).
- Update `docs/roadmap.md` (and its Russian mirror) with the remaining X-01 follow-ups
  (cross-file imports, stdio LSP server, stepping debugger) and current status.

## Decisions and alternatives

- Keep flat source files and existing slugs instead of moving docs into nested
  folders; navigation groups are config-driven, avoiding URL churn and preserving legacy
  docs builds/tests.
- Use a single `docs.js` asset for static search/Mermaid instead of duplicating indexes
  in every HTML page; no new Rust dependencies and deterministic output.
- Use built-in EN/RU UI string tables based on locale `lang` rather than requiring
  every model to specify UI copy; config carries titles/labels/navigation.
- Share the locale/content model by duplication between the YAML model and TypeScript
  website config, with parity tests enforcing they match (no new build-time coupling).
- Keep both languages as mirrored repository Markdown trees under `docs/en-US/` and
  `docs/ru-RU/` rather than runtime-only strings, so GitHub, the static site build, and
  the SPA docs are symmetrically bilingual.

## Compatibility, risks, and rollback

- Legacy single-locale models keep paths (`docs/index.html`, `docs/<slug>/index.html`)
  and CSS asset path; adding `docs.js` changes the report assets list, so update
  existing plugin/CLI expectations and tests. Rollback is confined to docs plugin,
  website docs files, and content mirrors.
- Large translated docs risk drift; parity tests check slug/H1/link groups and website
  parity compares static/React output. Missing Russian slug falls back to overview in
  language switch while validation/parity catches mismatches.
- Client-side Mermaid/search script uses progressive enhancement; without JavaScript
  pages remain readable Markdown/source. No network dependency is required for page
  load; Mermaid loader may fail gracefully with visible source.

## Open assumptions

- See `clarify.md` non-blockers: `/docs/ru-RU` URL layout, flat mirrored sources, optional
  front matter keys, and English labels fallback for future locales.

## Verification

- `cargo test -p dadl-plugin-docs` and relevant `dadl-cli` site build tests.
- `pnpm --dir apps/website test`, `pnpm --dir apps/website build`, and
  `pnpm website:parity`.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  and workspace Rust tests as feasible.
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`,
  `node scripts/sdd-state.mjs check`, and `node scripts/check-change-size.mjs`.
