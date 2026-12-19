# Plan

## Approach

1. **Kernel validation hook**:
   - add `Plugin` trait (`manifest`, default `validate_section`), store `Arc<dyn Plugin>`
     in registry with manifest map; `register(manifest)` wraps manifest-only plugin;
     `register_plugin(Arc<dyn Plugin>)`; `plugin(id)` accessor; manual `Debug`.
   - analyzer after resolution: for each declared root key, for each resolved plugin id
     where resolved provides section and plugin exists, call `validate_section(key, root,
     &mut analyzer.diagnostics)`.
2. **`dadl-plugin-site` crate**:
   - workspace member/deps; `html`/`site`/`preset-site` manifests and `Plugin` impls;
     `register`/`manifests`.
   - site parser/validator `parse_site(root, diagnostics) -> Option<SiteSpec>` with
     `RawValue` helpers, recursive HTML node validation (depth guard), route/asset path
     validation; own diagnostics `DADL_INVALID_SITE`.
   - renderer/builder `build_site(source, format, model_dir, out_dir) -> Result<BuildReport, Vec<Diagnostic>>`:
     parse source via parser; parse/validate site section; read/validate file assets first;
     write pages (HTML escaping, head generation, void elements) and assets under out dir;
     reject traversal; deterministic sorted report; `BuildReport` Serialize.
   - unit tests for validation/build/escaping/assets/traversal.
3. **Standard registry integration**:
   - `dadl-standard-plugins` add `dadl-plugin-site` dep; include site manifests in
     `standard_manifests`; `standard_registry` register app manifests then call
     `dadl_plugin_site::register`; update tests for 8 manifests/preset-site.
   - analyzer tests add site valid/invalid via standard registry; CLI plugins tests update
     list counts/order and lock hash.
4. **CLI `dadl build`**:
   - add `dadl-plugin-site` dep; `Commands::Build { path, out, format }`; read source,
     `check_document`, invalid -> emit_invalid exit 1; call site builder with model parent
     dir and out dir; build errors -> emit_invalid (diagnostics) exit 1; output report
     human/JSON.
   - CLI tests simple site build, escaping/assets, JSON report, invalid/missing plugin,
     traversal.
5. **Docs**:
   - new `docs/site.md` with schema/example/build command; update docs/plugins.md status,
     docs/language.md plugin site note/examples, docs/devtools.md build command,
     docs/roadmap.md P-04 status, README docs list/usage.

## Affected files and modules

- `Cargo.toml`, `Cargo.lock`
- `crates/dadl-kernel/src/lib.rs`
- `crates/dadl-plugin-site/**` (new)
- `crates/dadl-standard-plugins/Cargo.toml`, `src/lib.rs`
- `crates/dadl-analyzer/src/lib.rs` (hook invocation/tests)
- `crates/dadl-cli/Cargo.toml`, `src/main.rs`, tests
- `docs/site.md`, `docs/plugins.md`, `docs/language.md`, `docs/devtools.md`,
  `docs/roadmap.md`, `README.md`

## Documentation impact

- `docs/site.md`: site model schema, node/head/asset rules, `dadl build` usage/output.
- `docs/plugins.md`: kernel section validation hook; html/site/preset-site manifests/status.
- `docs/language.md`: `site` plugin section example/rule pointer.
- `docs/devtools.md`: `dadl build` command examples/output.
- `docs/roadmap.md`: P-04 progress and landing next steps.
- `README.md`: plugin/site docs link and build command example.

## Decisions and alternatives

- Kernel validation hook with RawValue + diagnostics → lets site plugin own its schema
  without moving core analyzer validators; fits plugin-first extension model.
- Static multi-page HTML builder with opaque asset content/files → simplest declarative
  site slice; arbitrary CSS/JS carried as assets, components/docs/wordmark extend later.
- Path-safe relative asset handling and pre-validation before writes → prevents partial
  output/traversal; deterministic report for tests/CI.

## Compatibility, risks, and rollback

- **Compatibility:** new plugin manifests/preset-site additive; app preset/lock hash
  unchanged; CLI gains build command; standard registry listing gains 3 manifests (tests
  updated).
- **Risk: escaping/HTML formatting mismatches** → explicit escape functions and unit
  tests for attr/text; stable indentation/order.
- **Risk: file assets relative paths/out traversal** → validate relative safe paths in
  validator and builder; canonicalize/check output prefix; read all file assets before
  writing.
- **Risk: analyzer hook borrow/trait object** → use resolved plugin ids list before
  mutably borrowing analyzer diagnostics; tests.
- **Rollback:** remove site crate/hook/build command/manifests/tests/docs.

## Open assumptions

- `clarify.md` decisions apply; component/documentation plugins remain follow-up slices.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`
- `cargo run -q -p dadl-cli -- plugins --format json` and model lock
- CLI `dadl build` smoke test
- `pnpm --dir apps/website test` and build
- `node scripts/check-change-size.mjs`, strict OpenSpec validation,
  `node scripts/sdd-state.mjs check` after `verify.md`
