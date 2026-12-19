# Plan

## Approach

1. **Kernel component render API**:
   - add `ComponentAsset`, `ComponentRender`, `Plugin::render_component` default trait method, `PluginRegistry::render_component`.
2. **Site component nodes/build**:
   - refactor `Node` into `Element`/`Component { name, props, path }`; parse `component`/`props` with path validation `DADL_INVALID_SITE`; allow exactly one of element/component.
   - expose `build_site_with_registry`; render all pages into memory; pass registry into `render_node`/`render_page`; collect component head/assets; validate asset paths; dedupe assets (error conflicting path content); write pages/assets after all render success; component assets included in report sorted.
3. **Wordmark plugin crate**:
   - workspace member/dep `dadl-plugin-wordmark`.
   - manifest/plugin/register + validation hook walking site nodes; renderer markup/head/assets; `assets/particle-wordmark.css` and `.js` ported from `apps/website` LandingPage/styles behavior.
   - unit tests validate valid/invalid props, render output/assets, JS contains key behavior markers.
4. **Preset/registry/CLI**:
   - site `preset_site_manifest` includes wordmark id; site test descriptors updated.
   - standard registry/plugin manifest integration (`standard_manifests`, `standard_registry`); update standard/plugins_cli tests (10 manifests order).
   - CLI `run_build` uses `standard_registry()` for `build_site_with_registry`.
5. **Landing example/tests**:
   - add `examples/website/dadl.yaml` (and inline site.css asset) with landing + docs config.
   - CLI test builds it to temp dir asserting report files and HTML/CSS/JS content; analyzer test wordmark component validation/missing renderer.
6. **Docs**:
   - add `docs/wordmark-plugin.md`; update site/docs-plugin/plugins/language/devtools/roadmap/README.

## Affected files and modules

- `Cargo.toml`, `Cargo.lock`
- `crates/dadl-kernel/src/lib.rs`
- `crates/dadl-plugin-site/src/site.rs`, `src/lib.rs`
- `crates/dadl-plugin-wordmark/**` (new)
- `crates/dadl-standard-plugins/Cargo.toml`, `src/lib.rs`
- `crates/dadl-cli/src/main.rs`, `tests/plugins_cli.rs`, `tests/site_build_cli.rs`
- `crates/dadl-analyzer/src/lib.rs` (tests)
- `examples/website/dadl.yaml` (new)
- `docs/wordmark-plugin.md`, `docs/site.md`, `docs/docs-plugin.md`, `docs/plugins.md`,
  `docs/language.md`, `docs/devtools.md`, `docs/roadmap.md`, `README.md`

## Documentation impact

- `docs/wordmark-plugin.md`: plugin props/renderer/assets/landing example usage.
- `docs/site.md`: component nodes/renderer dispatch/assets/preset-site includes wordmark.
- `docs/plugins.md`: kernel component hook/wordmark manifest/status.
- `docs/language.md`: component node reference and website example.
- `docs/devtools.md`: `dadl build examples/website/dadl.yaml` behavior.
- `docs/roadmap.md`: P-06 status.
- `README.md`: wordmark examples/docs links.

## Decisions and alternatives

- Component hook in kernel with plugin registry dispatch → generic for future UI
  components; site builder remains HTML renderer.
- Wordmark JS/CSS bundled in plugin via include_str → plugin owns behavior/assets;
  landing model only declares component props.
- Site build renders all pages/assets before writes → component/unknown asset errors
  leave no partial pages.
- Inline `site.css` in example model → declarative one-file landing model; docs plugin
  supplies docs CSS independently.

## Compatibility, risks, and rollback

- **Compatibility:** site element nodes/docs unchanged; preset-site lock hash changes
  (adds wordmark) — update tests; new component node additive.
- **Risk: JS parity divergence** → port LandingPage.tsx algorithm faithfully into
  `wordmark.js`; assertions check key constants/behaviors; visual browser E2E remains
  follow-up.
- **Risk: component asset conflicts/duplicates** → dedupe by path/content and error on
  conflicts; safe relative path validation; pre-write rendering.
- **Risk: preset-site standalone site crate tests missing wordmark/docs descriptors** →
  update test registry descriptors.
- **Rollback:** remove component hook/node/wordmark crate/preset include/example/tests/docs.

## Open assumptions

- `clarify.md` decisions apply; real-browser visual regression and Node/Vite plugin
  loading remain follow-ups.

## Verification

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `cargo run -q -p dadl-cli -- build examples/website/dadl.yaml --out <temp>` smoke
- `pnpm --dir apps/website test` and build
- OpenSpec/SDD checks after `verify.md`
