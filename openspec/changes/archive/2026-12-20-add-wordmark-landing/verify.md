# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-kernel/src/lib.rs, crates/dadl-plugin-site/**, crates/dadl-plugin-wordmark/**, crates/dadl-standard-plugins/**, crates/dadl-cli/**, crates/dadl-analyzer/src/lib.rs, examples/website/**, docs/wordmark-plugin.md, docs/site.md, docs/docs-plugin.md, docs/plugins.md, docs/language.md, docs/devtools.md, docs/roadmap.md, README.md

Planning fingerprint: `sha256:d2ef25b50f6cd9e90f8357f72522095793ed19c6c5d3c8f6d7b8965e84bcad85`

Implementation fingerprint: `sha256:1eba3b63526bf94a56bc1a88b780451347dde6d4419043ba67b59710b9601e92`

## Acceptance criteria

- [x] Site model accepts component nodes with props, dispatches enabled plugin renderers, injects markup/head, writes safe assets, and rejects unknown components/unsafe asset paths - evidence: kernel `dispatches_component_rendering_and_propagates_errors`; site `renders_component_nodes_and_dedupes_assets` and `rejects_unknown_component_and_unsafe_component_asset_before_writes`; CLI `build_rejects_unknown_component_and_invalid_wordmark_props` asserts no output on failure.
- [x] `@dadl/plugin-particle-wordmark` validates props, renders markup/assets, is in preset-site/standard registry, includes complete particle canvas behavior and reduced-motion fallback - evidence: wordmark crate tests (`validates_wordmark_component_props`, `renders_markup_head_and_assets`, `registers_manifest_with_component_and_site_dependency`); analyzed hook test; `dadl plugins` lists 10 manifests including wordmark/preset-site; assets assert default palette, `requestAnimationFrame`, `prefers-reduced-motion`, `IntersectionObserver`, `pagehide`.
- [x] `examples/website/dadl.yaml` validates and builds landing + docs pages/assets - evidence: CLI `build_renders_declarative_website_landing_and_docs` asserts merged pages/assets and landing/docs HTML, font, site CSS, wordmark CSS/JS; manual smoke build succeeded with report `docs/index.html`, `docs/language/index.html`, `docs/plugins/index.html`, `index.html` and assets `assets/particle-wordmark.css`, `assets/particle-wordmark.js`, `docs/docs.css`, `site.css`.
- [x] Tests/docs updated; fmt/clippy/workspace tests (PostgreSQL), website tests/build, and OpenSpec/SDD checks pass - evidence: all checks below; docs updated.

## OpenSpec scenarios

### dadl-plugin-kernel

- [x] Plugin component render hook / Component plugin supplies markup, head, and assets - evidence: kernel `dispatches_component_rendering_and_propagates_errors` asserts returned HTML/head/asset and `None` for unknown component.
- [x] Plugin component render hook / Component renderer error propagates - evidence: same kernel test asserts renderer `Err` diagnostic propagates with code/path.

### dadl-site-html-plugin

- [x] HTML and site plugin manifests / Site preset enables site section - evidence: site crate preset resolution test includes html/site/docs/wordmark/preset-site; analyzer site/docs hook tests and standard registry/CLI listing pass.
- [x] HTML and site plugin manifests / Missing site plugin rejected - evidence: existing analyzer/site CLI missing-capability tests pass unchanged.
- [x] Site component nodes and renderer dispatch / Component node renders through plugin - evidence: site `renders_component_nodes_and_dedupes_assets` asserts markup/head/asset report/write/dedupe; CLI website build asserts wordmark component rendered with assets.
- [x] Site component nodes and renderer dispatch / Unknown component or unsafe component asset rejected - evidence: site `rejects_unknown_component_and_unsafe_component_asset_before_writes` asserts `DADL_INVALID_SITE` and no out dir; CLI unknown component test asserts exit 1 and no output.

### dadl-wordmark-plugin

- [x] Particle wordmark plugin component / Wordmark component renders with assets - evidence: wordmark `renders_markup_head_and_assets` asserts escaped text, markup/canvas/h1, head asset links, CSS/JS behavior markers; CLI website build asserts built landing HTML and assets.
- [x] Particle wordmark plugin component / Invalid wordmark props rejected - evidence: wordmark `validates_wordmark_component_props` asserts `DADL_INVALID_WORDMARK` at text/colors/colors.0/extra; analyzer hook test asserts text/extra diagnostics; CLI invalid props asserts DADL_INVALID_WORDMARK and no output.
- [x] Declarative DADL website example / Website model builds static landing and docs - evidence: CLI `build_renders_declarative_website_landing_and_docs` asserts pages/assets/HTML/CSS/JS/docs links.
- [x] Declarative DADL website example / Website model rejects invalid component capability - evidence: CLI `build_rejects_unknown_component_and_invalid_wordmark_props` asserts unknown component and invalid wordmark diagnostics without writing output.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (kernel 7, site 7, wordmark 3, standard 3, analyzer 40, plugins_cli 3, site_build_cli 5, plus workspace data/postgres suites)
- `cargo run -q -p dadl-cli -- build examples/website/dadl.yaml --out <temp> --format json`: passed merged report
- `cargo run -q -p dadl-cli -- plugins --format json`: lists 10 manifests including wordmark and preset-site
- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-wordmark-landing --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after matching fingerprints/tasks

## Specification deviations

- None. The example model bundles its own local `README.md` + `docs/*.md` sources because docs source paths are deliberately relative to the model directory and reject `..` traversal; repository-wide docs bundling remains the existing `apps/website` behavior.

## Residual gaps

- Real-browser visual regression/screenshot parity and switching `apps/website`/runtime `--web-dir` deployment to generated output remain follow-ups (P-06 notes in roadmap).
- Local example docs are a small bundle rather than a copy of every repository doc page; browser parity harness should decide whether to share source docs or add a safe source-root option.
