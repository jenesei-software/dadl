# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-plugin-docs/src/docs.rs, crates/dadl-cli/tests/site_build_cli.rs, examples/website/dadl.yaml, removed examples/website/README.md and examples/website/docs/*, docs/docs-plugin.md, docs/wordmark-plugin.md, docs/site.md, docs/language.md, docs/roadmap.md, README.md

Planning fingerprint: `sha256:43a5af870844c81f881b3681116e06f5d14c895cadc1e9e96d31ada5e44dc063`

Implementation fingerprint: `sha256:160bcdccbe8d43e2852d684e68fd77bff5cd2d51d3f510c33a84469bee53b826`

## Acceptance criteria

- [x] Docs schema supports optional model-relative `docs.source_root` (including `..`), validates unsafe/missing roots, and resolves sources/patterns relative to it - evidence: docs `validates_docs_schema` (valid `../..`, invalid `/abs/root` at `docs.source_root`) and `resolves_sources_from_explicit_source_root` (nested model dir + root docs resolution; missing root fails `DADL_INVALID_DOCS` at `docs.source_root` without output).
- [x] `examples/website/dadl.yaml` bundles repository README + all `docs/*.md` page via `source_root: ../..`; local placeholder docs removed - evidence: model config; CLI smoke report includes overview `docs/index.html`, 15 repository docs slug pages, landing, `404.html`; test derives expected pages from repository `docs/*.md`.
- [x] CLI website build assertions verify full docs bundle/links/sidebar and assets - evidence: `build_renders_declarative_website_landing_and_docs` iterates `docs/*.md`, asserts pages set, overview links to language/runtime/wordmark, language sidebar overview link, wordmark page title/plugin link.
- [x] Tests/docs updated; fmt/clippy/workspace tests/website tests/build/OpenSpec checks pass - evidence: checks below.

## OpenSpec scenarios

### dadl-docs-plugin

- [x] Docs configuration and source validation / Valid docs declaration accepted - evidence: docs `validates_docs_schema` accepts `source_root: ../..`.
- [x] Docs configuration and source validation / Sources resolve from explicit source_root - evidence: docs `resolves_sources_from_explicit_source_root` builds README + docs/*.md relative to `../..` root and rewrites links; CLI website model build.
- [x] Docs configuration and source validation / Invalid docs configuration or sources rejected - evidence: docs schema invalid source_root `/abs/root` path diagnostic; missing source_root build diagnostic without output; existing invalid source resolution tests pass.

### dadl-wordmark-plugin

- [x] Declarative DADL website example / Website model builds static landing and docs - evidence: CLI website build test asserts all repo docs pages and assets; smoke build succeeded.
- [x] Declarative DADL website example / Website docs bundle repository Markdown - evidence: CLI test expected pages derived from repository `docs/*.md`; overview/sidebar/page link assertions.
- [x] Declarative DADL website example / Website model rejects invalid component capability - evidence: existing CLI unknown/invalid component tests pass.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (docs plugin 5, CLI site_build_cli 5, analyzer 40, plus workspace suites)
- `cargo run -q -p dadl-cli -- build examples/website/dadl.yaml --out <temp> --format json`: passed; report contains `404.html`, `index.html`, `docs/index.html`, all 15 `docs/*.md` slug pages, assets
- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-website-docs-bundle --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. `source_root` is an explicit trusted build option allowing `..` only for the directory root; source entries themselves remain traversal-free safe relative patterns.

## Residual gaps

- Real-browser visual/screenshot parity harness remains follow-up.
