# Plan

## Approach

1. **Docs `source_root`** (`crates/dadl-plugin-docs/src/docs.rs`):
   - add optional `source_root: Option<String>` to `DocsSpec`, allow key in schema;
   - validate model-relative directory syntax allowing `..` segments (no absolute,
     backslash, wildcard, query/hash, trailing slash, empty/`.` segments);
   - resolve configured root relative model dir and fail `DADL_INVALID_DOCS` at
     `docs.source_root` if missing/not a directory before source resolution;
   - resolve sources/patterns relative to that root (`build_docs`).
2. **Tests**:
   - docs crate tests: valid schema with `source_root`, invalid source_root syntax,
     build using nested temp model dir + source_root resolving repo-like root docs;
     missing source_root error and no output;
   - CLI website build test: assert report pages include `404.html`, `index.html`,
     overview `docs/index.html`, and every repository `docs/*.md` slug page; assets
     unchanged; representative docs content/links/sidebar entries.
3. **Example model**:
   - set `docs.source_root: ../..` in `examples/website/dadl.yaml`;
   - remove placeholder `examples/website/README.md`, `examples/website/docs/language.md`,
     `examples/website/docs/plugins.md`.
4. **Docs/roadmap** updates.

## Affected files

- `crates/dadl-plugin-docs/src/docs.rs`
- `crates/dadl-cli/tests/site_build_cli.rs`
- `examples/website/dadl.yaml`, delete local example README/docs
- `docs/docs-plugin.md`, `docs/wordmark-plugin.md`, `docs/roadmap.md`, `README.md`
  (and any schema list references)

## Documentation impact

- `docs/docs-plugin.md`: document optional `source_root` (trusted model-relative
  directory, `..` support, missing-root diagnostics) and example usage.
- `docs/wordmark-plugin.md`: example bundles repository README + `docs/*.md` via
  `source_root: ../..`.
- `docs/roadmap.md`: full docs bundle parity progressed; browser visual harness remains.
- `README.md`: declarative website example documents full repository docs bundle.
- `docs/language.md`/`docs/site.md`: mention `source_root` where docs schema is listed.

## Decisions and alternatives

- Explicit `source_root` preserves safety of individual source pattern/path validation
  while allowing repository-root docs from `examples/website`.
- Remove local placeholder docs instead of keeping duplicate copies that drift.
- Keep `source_root` build-time checked (validation has no model dir), matching source
  existence behavior.

## Compatibility, risks, rollback

- Existing docs models without `source_root` resolve relative to model dir unchanged.
- Risk: source_root reads markdown outside model dir -> explicit opt-in, documented as
  trusted build option; output paths still derived only from safe sources/slugs.
- Rollback: remove `source_root` schema/resolution, restore local example docs, tests/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `cargo run -q -p dadl-cli -- build examples/website/dadl.yaml --out <temp> --format json`
- `pnpm --dir apps/website test` and build
- `node scripts/check-change-size.mjs`, strict OpenSpec validation, `sdd-state` check
