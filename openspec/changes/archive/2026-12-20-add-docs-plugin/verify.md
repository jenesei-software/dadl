# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-plugin-docs/**, crates/dadl-plugin-site/**, crates/dadl-standard-plugins/**, crates/dadl-cli/**, crates/dadl-analyzer/src/lib.rs, docs/docs-plugin.md, docs/site.md, docs/plugins.md, docs/language.md, docs/devtools.md, docs/roadmap.md, README.md

Planning fingerprint: `sha256:348b89c7a6f23e2625461aaeb168d87843111b208640dbd4cb67ae45618a70fd`

Implementation fingerprint: `sha256:b542096985b6518f94e983e4cd447ffdeed1a8102ea6b54576128b696b3d85a4`

## Acceptance criteria

- [x] `@dadl/plugin-docs` registered/listed via standard registry and `@dadl/preset-site` includes docs; models without docs capability fail `docs` with `DADL_MISSING_CAPABILITY` - evidence: docs plugin crate/register; site preset manifest includes docs; standard registry 9 manifests; analyzer `kernel_invokes_docs_plugin_validation_hook` asserts missing capability without docs validator; `plugins_cli` lists 9 plugins including docs/preset-site.
- [x] `docs` schema/source validation diagnostics and build source errors fail `DADL_INVALID_DOCS` - evidence: docs crate `validates_docs_schema` and `build_reports_source_errors_before_writing`; CLI docs build test; analyzer docs hook invalid test `docs.sources` empty.
- [x] `dadl build` generates docs overview/slug pages with Markdown HTML, heading ids, sidebar/TOC, rewritten links, external attrs, docs CSS and merged report - evidence: docs crate build test asserts pages/assets/navigation/TOC/links/CSS; CLI `build_generates_docs_pages_and_merges_report` asserts merged pages/assets and page HTML.
- [x] Tests/docs updated; fmt/clippy/workspace tests (PostgreSQL), website tests/build, and SDD/OpenSpec checks pass - evidence: workspace tests pass; fmt/clippy pass; website 10 tests + build; docs/docs-plugin.md + related docs updated.

## OpenSpec scenarios

### dadl-docs-plugin

- [x] Docs plugin manifest and preset integration / Site preset includes docs capability - evidence: analyzer docs hook test with preset-site resolves docs plugin; standard/plugins_cli listing; CLI build docs test.
- [x] Docs plugin manifest and preset integration / Missing docs plugin rejected - evidence: analyzer test `no_docs_plugin` asserts `DADL_MISSING_CAPABILITY` at docs and no `DADL_INVALID_DOCS`.
- [x] Docs configuration and source validation / Valid docs declaration accepted - evidence: docs crate `validates_docs_schema` valid case; analyzer docs hook valid model.
- [x] Docs configuration and source validation / Invalid docs configuration or sources rejected - evidence: docs crate invalid schema paths (`docs.unknown`, `docs.base_path`, `docs.sources`, `docs.overview`, `docs.stylesheets.0`); source errors tests; analyzer docs hook `docs.sources` empty.
- [x] Static docs rendering and link routing / Docs pages render with navigation, TOC, and routing - evidence: docs crate build test asserts `docs/index.html`, `docs/language/index.html`, `docs/docs.css`, titles, sidebar active/others, heading ids, TOC, internal/external link rewriting; CLI docs build test merged report.
- [x] Static docs rendering and link routing / Build errors leave docs pages unwritten - evidence: docs crate `build_reports_source_errors_before_writing` asserts missing source creates no out dir and unmatched overview errors before writes; docs rendering/source reads occur before docs file writes.

### dadl-site-html-plugin

- [x] HTML and site plugin manifests / Site preset enables site section - evidence: analyzer site hook test preset-site valid; standard registry/CLI listing includes docs in preset-site; site crate preset resolution test updated.
- [x] HTML and site plugin manifests / Missing site plugin rejected - evidence: existing site plugin/analyzer tests unchanged and pass; site build CLI missing plugin test passes.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (including dadl-plugin-docs 4, analyzer 39, site/standard/CLI tests)
- `cargo run -q -p dadl-cli -- plugins --format json`: lists 9 manifests including docs and preset-site
- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-docs-plugin --type change --strict --no-interactive`: valid
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after marking tasks complete with matching fingerprints

## Specification deviations

- None. Static docs pages do not include client-side SPA unknown-route fallback, search, versioning, or Mermaid rendering (out of scope/documented).

## Residual gaps

- Wordmark component plugin and declarative landing example model/parity tests remain next (P-06); dynamic docs routing/SPA fallback and Node/Vite plugin loading remain follow-ups.
