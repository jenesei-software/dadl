# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: .github/workflows/website-pages.yml, README.md, crates/dadl-cli/**, crates/dadl-plugin-docs/**, crates/dadl-plugin-site/**, docs/en-US/**, docs/ru-RU/**, examples/website/dadl.yaml

Planning fingerprint: `sha256:d60d39ac20fea2baa6d748f812861c9c922451ec4bcab780d3fe809fdcf26ac6`

Implementation fingerprint: `sha256:67f2141d5a9f18c02615ef9e9f0b1322c361e14cf20566a53e8a6ffd797fe88c`

## Acceptance criteria

- [x] `site.base_path` and `--base-path` accept safe absolute prefixes and normalize trailing slash/root forms; invalid values fail with path-scoped diagnostics before output writes - evidence: `applies_site_base_path_to_root_relative_urls`, `applies_base_path_override_and_rebases_component_markup`, `build_applies_base_path_override_to_site_and_docs` assert normalization, invalid `site.base_path` diagnostics, and no output directory writes.
- [x] A site built with base path `/dadl` emits unchanged relative output files while root-relative links/assets/head/component URLs are prefixed with `/dadl` - evidence: site plugin base-path tests cover head stylesheets/scripts, element href/src, external/protocol-relative/relative exceptions, component head markup; CLI test asserts landing/wordmark/site CSS/JS links and no `dadl/` output directory.
- [x] Docs pages built with effective base path `/dadl` keep `docs/...` output paths and prefix CSS/JS, sidebar/TOC links, internal `.md` rewrites, language switch, search index URLs, metadata URLs, and landing/brand links - evidence: `applies_site_base_path_to_docs_urls_without_changing_output_paths` asserts `/dadl/docs/...` URLs and `docs/...` page paths; CLI test asserts localized Russian/English docs links and `docs.js` search URLs.
- [x] `dadl build --base-path /dadl` overrides model settings for both site and docs; without a base path existing outputs remain root-relative/unchanged - evidence: `build_applies_base_path_override_to_site_and_docs` passes; existing site/docs/website parity tests pass with no base path.
- [x] Website Pages workflow builds using `configure-pages` `base_path` and produces working project-subpath links; docs/tests cover the behavior - evidence: `.github/workflows/website-pages.yml` runs `configure-pages` first and passes `steps.pages.outputs.base_path || '/'` to `--base-path`; CLI base-path test verifies generated links/output; README/docs updated.

## OpenSpec scenarios

### dadl-site-html-plugin

- [x] Declarative site model validation / Valid site model accepted - evidence: existing site validation tests pass with optional `base_path`.
- [x] Declarative site model validation / Invalid site model rejected - evidence: existing invalid site tests plus base-path invalid test pass.
- [x] Declarative site model validation / Site base_path validation - evidence: `applies_site_base_path_to_root_relative_urls` asserts `/dadl/` normalization and invalid relative `dadl` diagnostic at `site.base_path`.
- [x] Static site build and CLI / Build renders pages and assets - evidence: existing site build tests pass unchanged.
- [x] Static site build and CLI / Build rejects invalid or unsafe input - evidence: existing site CLI tests pass.
- [x] Static site build and CLI / Not-found page builds to 404.html - evidence: existing not-found test passes; CLI base-path test asserts rebased `/dadl/docs` and `/dadl/` not-found links.
- [x] Static site build and CLI / Invalid not-found reference rejected - evidence: existing test passes.
- [x] Static site build and CLI / Site base path prefixes output URLs - evidence: `applies_site_base_path_to_root_relative_urls` and `applies_base_path_override_and_rebases_component_markup` pass.
- [x] Static site build and CLI / CLI base path override applies to build - evidence: `build_applies_base_path_override_to_site_and_docs` asserts override, `/dadl` output prefixes, and invalid override failure before writes.
- [x] Site component nodes and renderer dispatch / Component node renders through plugin - evidence: existing component test passes; override test asserts `/override/assets/badge.css` component head rebasing.
- [x] Site component nodes and renderer dispatch / Unknown component or unsafe component asset rejected - evidence: existing test passes.

### dadl-docs-plugin

- [x] Static docs rendering and link routing / Docs pages render with navigation, TOC, and routing - evidence: existing docs plugin tests pass.
- [x] Static docs rendering and link routing / Docs pages render localized navigation, language switch, and routing - evidence: existing localized docs test passes.
- [x] Static docs rendering and link routing / Docs output URLs honor effective base path - evidence: `applies_site_base_path_to_docs_urls_without_changing_output_paths` passes for `site.base_path` and override with unchanged `docs/...` outputs.
- [x] Static docs rendering and link routing / Build errors leave docs pages unwritten - evidence: existing docs error tests pass.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test -p dadl-plugin-site`: 10 passed
- `cargo test -p dadl-plugin-docs`: 9 passed
- `cargo test -p dadl-cli --test site_build_cli`: 6 passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/website test`: 26 passed
- `pnpm --dir apps/website build`: passed
- `pnpm website:parity`: 4 passed
- `pnpm --dir apps/web-runtime test`: 15 passed; `pnpm --dir apps/studio test`: 11 passed
- `node scripts/sdd-state.mjs check`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed (40/40)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --archived --strict --no-interactive`: passed (74/74)

## Specification deviations

- None.

## Residual gaps

- Vite React website/web-runtime/Studio SPA bundles do not support a runtime base path yet; this change targets declarative static site/docs generation used by the GitHub Pages workflow.
- Inline CSS/JS asset contents are not rewritten; only generated HTML `href`/`src` URLs and head stylesheet/script links are rebased.
