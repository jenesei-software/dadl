# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-kernel/**, crates/dadl-plugin-site/**, crates/dadl-standard-plugins/**, crates/dadl-analyzer/**, crates/dadl-cli/**, docs/site.md, docs/plugins.md, docs/language.md, docs/devtools.md, docs/roadmap.md, README.md

Planning fingerprint: `sha256:5f29f8f3db8c968a173b839815ff1752bb1b3a5abde198ef85f720fef3473e18`

Implementation fingerprint: `sha256:fd8e347451bcfdd5066b2fc9a5955cb57a1bdce5cda3cfe32826d067d836d643`

## Acceptance criteria

- [x] Kernel supports section validation hooks and analyzer calls enabled plugins' validators for plugin-provided sections - evidence: `Plugin` trait + `PluginRegistry::register_plugin`/`plugin`; analyzer loops enabled resolved section providers and calls `validate_section`; analyzer test `kernel_invokes_plugin_section_validation_hooks` asserts valid site passes, BadTag gives `DADL_INVALID_SITE`, and missing site plugin gives `DADL_MISSING_CAPABILITY` without site validator diagnostics.
- [x] `@dadl/plugin-html`, `@dadl/plugin-site`, `@dadl/preset-site` registered/listed/resolved with stable lock hash and site validation/rejection - evidence: `dadl-plugin-site` crate manifests/plugin impls; standard registry includes 8 manifests; `dadl-standard-plugins` 3 tests + `plugins_cli` 3 tests pass (list count/order/preset-site resolution); site crate valid/invalid diagnostics tests pass.
- [x] `dadl build` renders valid site models to deterministic static HTML/CSS/JS/assets with escaping/head/routes/inline+file assets and fails on invalid/missing plugin/section/asset/traversal - evidence: site crate 5 tests cover HTML escaping/head/routes/assets/file asset/missing file; `site_build_cli` 2 tests cover human+JSON build output, escaped HTML, asset files, missing plugin, invalid route traversal, missing site section.
- [x] Docs/website updated; fmt/clippy/workspace tests (PostgreSQL), CLI build tests, and OpenSpec/SDD checks pass - evidence: docs site/plugins/language/devtools/roadmap/README updated; fmt/clippy passed; workspace tests passed with PostgreSQL env; website 10 tests + build passed; CLI `plugins --model examples/issue-tracker/dadl.yaml` still returns same preset-app lock hash.

## OpenSpec scenarios

### dadl-plugin-kernel

- [x] Plugin section validation hooks / Enabled plugin validator runs for its section - evidence: analyzer hook test valid site and `DADL_INVALID_SITE` BadTag; site crate validation tests.
- [x] Plugin section validation hooks / Disabled plugin validator does not run - evidence: analyzer hook test declares site without preset-site; asserts missing capability and no `DADL_INVALID_SITE`.

### dadl-site-html-plugin

- [x] HTML and site plugin manifests / Site preset enables site section - evidence: analyzer hook test preset-site valid; standard/plugin registry tests and CLI plugin lock listing.
- [x] HTML and site plugin manifests / Missing site plugin rejected - evidence: analyzer hook test and CLI build missing-plugin test both assert `DADL_MISSING_CAPABILITY` at site/no output.
- [x] Declarative site model validation / Valid site model accepted - evidence: site crate validation test valid tree/head/routes/assets; CLI build valid model passes.
- [x] Declarative site model validation / Invalid site model rejected - evidence: site crate invalid test asserts paths for BadTag, nested attr, page id, bad/duplicate route, unknown page, unsafe/missing/duplicate asset declarations; CLI traversal test asserts `DADL_INVALID_SITE`.
- [x] Static site build and CLI / Build renders pages and assets - evidence: site crate build tests assert pages/index, about/index, escaping, fonts/head/styles/scripts, void img, inline/file assets and report; CLI tests assert human/JSON report and files.
- [x] Static site build and CLI / Build rejects invalid or unsafe input - evidence: CLI missing-plugin/invalid-traversal/no-site tests exit 1 with diagnostics and no output dir; site crate missing file asset fails before output creation.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (including dadl-plugin-site 5, analyzer 38, standard-plugins 3, plugins_cli 3, site_build_cli 2)
- `cargo run -q -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --format json`: valid, 5 plugins, unchanged lock hash
- `cargo run -q -p dadl-cli -- build --help`: shows build command/args
- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-site-html-plugin --type change --strict --no-interactive`: valid
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after marking tasks complete with matching fingerprints

## Specification deviations

- None. Component nodes (wordmark) and dynamic docs routes remain explicitly out of scope for this slice as documented in proposal/clarify and `docs/site.md`.

## Residual gaps

- Wordmark/component plugin node rendering, docs Markdown collection/dynamic docs routes, and Node/Vite external plugin host remain next roadmap steps; site section is validated/built by the plugin without being stored in the core `ApplicationModel`.
