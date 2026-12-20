# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.lock, README.md, apps/website/**, crates/dadl-cli/tests/site_build_cli.rs, crates/dadl-plugin-docs/**, docs/en-US/**, docs/ru-RU/**, examples/website/dadl.yaml

Planning fingerprint: `sha256:30d19ac31e51013bfd46d1ddc82ad89bdd74d377e86310c9cb104af0013c44af`

Implementation fingerprint: `sha256:9f13844750ec63f8a3d5d2a00d0d82977dc411a798bff269ea3da30bb8643399`

## Acceptance criteria

- [x] Legacy single-locale docs models build with unchanged output paths and behavior - evidence: `cargo test -p dadl-plugin-docs` (`builds_overview_and_docs_pages_with_navigation_toc_and_links`, `resolves_sources_from_explicit_source_root`, `build_reports_source_errors_before_writing`) and `cargo test -p dadl-cli --test site_build_cli` (`build_generates_docs_pages_and_merges_report`) pass; legacy pages stay under `docs/` and assets now include `docs/docs.css` + `docs/docs.js`.
- [x] A localized docs model builds `/docs`, `/docs/<slug>`, `/docs/ru-RU`, and `/docs/ru-RU/<slug>` pages with grouped sidebar, search input, language switch links, localized labels/meta, callouts, and Mermaid containers - evidence: `builds_localized_docs_with_navigation_search_and_enhancements` passes; `cargo run -q -p dadl-cli -- build examples/website/dadl.yaml` emits both locale page sets and `docs/docs.js`, verified by `site_build_cli` and parity build.
- [x] Invalid locale/navigation/source configuration fails with path-scoped `DADL_INVALID_DOCS` diagnostics before writing files - evidence: `rejects_invalid_locales_and_navigation_before_writing` and `build_reports_source_errors_before_writing` assert locale code, unknown locale/navigation properties, duplicate navigation items, empty sources, unknown navigation slug, unmatched overview, and no output directory writes.
- [x] Website app renders the same bilingual grouped documentation, locale-scoped search, language switch, localized metadata, and static route HTML for both locales; `pnpm website:parity` passes against the declarative website - evidence: `pnpm --dir apps/website test` (26 passed), `pnpm --dir apps/website build` (tsc + Vite succeeded, emits `dist/docs/ru-RU/**`), and `pnpm website:parity` (4 passed).
- [x] Every repository documentation page has a Russian mirror and the English concept page is available; navigation labels/slugs match across locales - evidence: `bilingual docs content parity` test compares en-US/ru-RU slug sets and H1 presence; both directories contain the same 17 files; `App.test.tsx` renders English/Russian concept/language routes and language switch.
- [x] Roadmap/backlog documents the remaining X-01 follow-ups and current status - evidence: `docs/en-US/roadmap.md` and `docs/ru-RU/roadmap.md` include X-06 cross-file imports, X-07 stdio JSON-RPC LSP server, and X-08 expression/workflow stepping debugger; `bilingual docs content parity` asserts roadmap tokens.

## OpenSpec scenarios

### dadl-docs-plugin

- [x] Docs configuration and source validation / Valid docs declaration accepted - evidence: `validates_docs_schema` accepts legacy top-level sources/overview and localized declarations.
- [x] Docs configuration and source validation / Valid localized docs declaration accepted - evidence: `validates_docs_schema` accepts ordered `en-US`/`ru-RU` locales with navigation.
- [x] Docs configuration and source validation / Sources resolve from explicit source_root - evidence: `resolves_sources_from_explicit_source_root` passes.
- [x] Docs configuration and source validation / Invalid docs configuration or sources rejected - evidence: `validates_docs_schema`, `rejects_invalid_locales_and_navigation_before_writing`, and `build_reports_source_errors_before_writing` assert `DADL_INVALID_DOCS` paths and no writes.
- [x] Static docs rendering and link routing / Docs pages render with navigation, TOC, and routing - evidence: `builds_overview_and_docs_pages_with_navigation_toc_and_links` asserts overview/doc paths, sidebar anchors, TOC ids, rewritten/internal/external links, and report lists.
- [x] Static docs rendering and link routing / Docs pages render localized navigation, language switch, and routing - evidence: `builds_localized_docs_with_navigation_search_and_enhancements` asserts `/docs/ru-RU/**` pages, grouped headings, `EN-US`/`RU-RU` switch hrefs, localized labels/meta, and locale-aware `.md` links.
- [x] Static docs rendering and link routing / Build errors leave docs pages unwritten - evidence: plugin error tests assert `!out.exists()` before writes.
- [x] Docs page enhancements and static search / Front matter, callouts, Mermaid, and search payload render - evidence: localized plugin test asserts front matter removed from body and applied to title/description, `callout-note` blockquote, `.mermaid` container with source, generated `docs.js` index/script; legacy title fallback covered by existing tests.
- [x] Localized docs labels and metadata / Localized metadata and chrome emitted per locale - evidence: localized plugin test asserts `lang="en-US"`/`lang="ru-RU"`, localized titles/search/TOC/landing labels and language-switch anchors/metadata.

### dadl-website

- [x] Bundled Markdown documentation browser / Documentation renders with navigation and TOC - evidence: `App.test.tsx` direct-deep-link test and parity test pass.
- [x] Bundled Markdown documentation browser / Documentation renders localized grouped navigation and language switch - evidence: Russian docs App test asserts localized H1/chrome/groups/TOC/search labels and switch; parity test checks every locale page's groups, active state, and locale links.
- [x] Bundled Markdown documentation browser / Markdown links route internally - evidence: `App.test.tsx` relative Markdown link navigation test and `rewriteRenderedLinks` tests pass.
- [x] Bundled Markdown documentation browser / Locale-scoped links, search, and language switching - evidence: App language-switch test navigates `/docs/ru-RU/language` -> `/docs/language`; locale search UI test asserts `/docs/ru-RU/language` result and localized no-results.
- [x] Bundled Markdown documentation browser / Unknown route or doc is handled - evidence: `App.test.tsx` English and localized missing-doc/non-docs not-found tests pass.
- [x] Route SEO, Open Graph, and social preview metadata / Route metadata updates and static route pages are emitted - evidence: `experience.test.tsx` SPA metadata and static route HTML tests pass.
- [x] Route SEO, Open Graph, and social preview metadata / Localized metadata and static route pages are emitted - evidence: `experience.test.tsx` asserts `/docs/ru-RU` and `/docs/ru-RU/language` metadata/canonical static HTML; `pnpm --dir apps/website build` emits those files.
- [x] Bundled documentation search / Search finds and navigates to matching docs - evidence: `experience.test.tsx` English search/navigation/no-results test passes.
- [x] Bundled documentation search / Search finds and navigates within the active locale - evidence: `experience.test.tsx` Russian search scoping/navigation/no-results test and `searchDocs` assertions pass.
- [x] Declarative static website parity harness / Static docs match website docs metadata and rendering - evidence: parity test iterates every locale entry and compares static/React titles, grouped sidebar, TOC/headings, metadata, and links.
- [x] Declarative static website parity harness / Static landing and styles match prototype contract - evidence: existing parity landing/CSS tests pass in `pnpm website:parity`.
- [x] Declarative static website parity harness / Static and React docs match for every locale - evidence: parity test runs both `docLocales` (`en-US`, `ru-RU`) against built model output and passes.
- [x] Bilingual documentation content and roadmap backlog / Every docs page has a Russian mirror and backlog entries are present - evidence: `bilingual docs content parity` test asserts equal slug sets and roadmap X-06/X-07/X-08 entries in both languages.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test -p dadl-plugin-docs`: 8 passed
- `cargo test -p dadl-cli --test site_build_cli`: 5 passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/website test`: 26 passed
- `pnpm --dir apps/website build`: passed (emits `dist/docs/ru-RU/**`)
- `pnpm website:parity`: 4 passed
- `pnpm --dir apps/web-runtime test`: 15 passed; `pnpm --dir apps/studio test`: 11 passed
- `node scripts/sdd-state.mjs check`: passed
- `node scripts/check-change-size.mjs`: passed (1 change within 4 capabilities/24 scenarios)
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed (40/40)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed (sdd-loop valid)
- `npx --yes @fission-ai/openspec@1.15.0 validate --archived --strict --no-interactive`: passed (73/73)

## Specification deviations

- None.

## Residual gaps

- Static docs search is client-side and Mermaid loading is progressive via the generated `docs.js`; server-side docs search and full article SSR remain out of scope.
- GitHub Pages deployment remains skipped for private repositories without a Pages-capable plan; static `dist-site` output still works on any host.
