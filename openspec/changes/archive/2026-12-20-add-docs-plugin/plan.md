# Plan

## Approach

1. **Dependencies/crate**:
   - add workspace `pulldown-cmark = "0.13"`, member/dep `dadl-plugin-docs`.
   - `crates/dadl-plugin-docs`: `lib.rs` (manifest/Plugin/register/reexports),
     `docs.rs` (schema parse/validate, source resolution, markdown render/link/heading
     processing, HTML page/sidebar/TOC/theme CSS, build/report).
2. **Docs schema/validation**:
   - RawValue parser `parse_docs_section(root, diagnostics) -> Option<DocsSpec>` with
     allowed keys/title/brand/base_path/sources/overview/stylesheets/scripts; safe path
     helpers; diagnostics `DADL_INVALID_DOCS`.
   - `DocsPlugin::validate_section("docs")` invokes parser.
   - `manifests()`/`register` add `@dadl/plugin-docs`.
3. **Source resolution/render/build**:
   - safe relative `.md` path + final-segment `*` matching using std fs read_dir;
     dedupe/sort; overview selection; slug/title derivation; duplicate/no-match/read/
     overview diagnostics before writes.
   - Render markdown with pulldown-cmark (`Options::ENABLE_TABLES |
     ENABLE_STRIKETHROUGH | ENABLE_TASKLISTS | ENABLE_FOOTNOTES`); extract H2/H3 headings
     outside fences & dedupe slug ids; inject heading ids; rewrite anchor hrefs
     (relative `.md` -> base route, external attrs); render full docs page HTML with
     dark CSS/sidebar/TOC/optional stylesheets/scripts; write pages + docs.css.
   - `DocsBuildReport { pages, assets }` Serialize; absent docs section -> empty report.
4. **Standard registry/preset/CLI**:
   - site crate `preset_site_manifest` includes docs plugin id; site crate test update.
   - standard crate dep docs; `standard_manifests` includes docs; `standard_registry`
     registers docs plugin; update standard tests counts/order.
   - CLI dep docs? CLI calls `dadl_plugin_docs::build_docs`; add dep; run_build runs
     site build then docs build, merges reports (sort/dedupe), outputs merged report.
   - update plugins_cli counts/order (9 manifests; preset-site includes docs).
   - docs crate unit tests + CLI build docs test + analyzer docs hook test.
5. **Docs**:
   - new `docs/docs-plugin.md`; update `docs/site.md`, `docs/plugins.md`,
     `docs/language.md`, `docs/devtools.md`, `docs/roadmap.md`, README.

## Affected files and modules

- `Cargo.toml`, `Cargo.lock`
- `crates/dadl-plugin-docs/**` (new)
- `crates/dadl-plugin-site/src/lib.rs` (preset-site manifest/tests)
- `crates/dadl-standard-plugins/Cargo.toml`, `src/lib.rs`
- `crates/dadl-cli/Cargo.toml`, `src/main.rs`, `tests/plugins_cli.rs`,
  `tests/site_build_cli.rs`
- `crates/dadl-analyzer/src/lib.rs` (tests)
- `docs/docs-plugin.md`, `docs/site.md`, `docs/plugins.md`, `docs/language.md`,
  `docs/devtools.md`, `docs/roadmap.md`, `README.md`

## Documentation impact

- `docs/docs-plugin.md`: docs schema, source patterns, layout/link routing, build report.
- `docs/site.md`: docs plugin integration/preset-site.
- `docs/plugins.md`: docs plugin manifest/preset/status.
- `docs/language.md`: `docs` plugin section pointer.
- `docs/devtools.md`: docs build behavior/report pages/assets.
- `docs/roadmap.md`: P-05 status and landing next steps.
- `README.md`: docs plugin link/usage.

## Decisions and alternatives

- Static pre-rendered docs pages per slug → no client router required; works with any
  static host/runtime `--web-dir`; matches existing docs rendering features.
- Rust pulldown-cmark renderer + post-processing → deterministic build-time HTML without
  Node dependency; website JS stays unchanged.
- Manual source pattern resolver (no glob dependency) → predictable Windows paths and
  safe relative patterns.
- Separate docs plugin crate/build step merged by CLI → no circular dependency between
  site and docs plugins; shared site build remains focused.

## Compatibility, risks, and rollback

- **Compatibility:** additive docs section/asset/pages; existing site models without docs
  section unchanged; preset-site lock hash changes (now includes docs) — update tests.
- **Risk: Markdown/HTML link/heading post-processing edge cases** → tests for headings,
  fences, internal/external links, tables; simple deterministic scanners.
- **Risk: Windows path matching** → normalize relative paths to `/`, validate safe
  patterns, read_dir prefix/suffix matching.
- **Risk: partial output on docs failure** → docs build validates/renders all pages/files
  in memory before creating/writing docs files; CLI validates model first.
- **Rollback:** remove docs crate/dep/preset include/CLI merge/tests/docs.

## Open assumptions

- `clarify.md` decisions apply; docs search/versioning/SPA fallback/wordmark remain
  follow-ups.

## Verification

- `cargo fmt --all -- --check`, clippy workspace
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `cargo run -p dadl-cli -- plugins --format json` + CLI build smoke
- `pnpm --dir apps/website test` and build
- OpenSpec/SDD checks after `verify.md`
