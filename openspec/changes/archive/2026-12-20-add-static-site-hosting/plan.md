# Plan

## Approach

1. **Site not_found schema/build** (`crates/dadl-plugin-site/src/site.rs`):
   - add `not_found: Option<String>` to `SiteSpec` and allow `not_found` in site keys;
   - parse optional non-empty string, validate referenced page exists (`site.not_found`);
   - render not_found page alongside routes before writes, collect component assets/head,
     write `404.html`, include in report pages;
   - extend site validation/build tests.
2. **Runtime static 404 fallback** (`crates/dadl-runtime/src/web.rs`):
   - if `<web-dir>/404.html` exists use `not_found_service(ServeFile::new(404.html))`;
   - keep SPA `fallback(ServeFile(index.html))` otherwise;
   - extend `tests/web_hosting.rs` for 404 content/status and API precedence.
3. **Website example** (`examples/website/dadl.yaml`):
   - add `not_found` page, `site.js` asset/head script, `.not-found-page` styles;
   - extend CLI `site_build_cli` assertions for `404.html`, `assets/site.js`, and copy.
4. **Docs/roadmap**:
   - update `docs/site.md`, `docs/devtools.md`, `docs/runtime.md`,
     `docs/wordmark-plugin.md`, `docs/roadmap.md`, `README.md` hosting notes.

## Affected files

- `crates/dadl-plugin-site/src/site.rs`
- `crates/dadl-runtime/src/web.rs`, `crates/dadl-runtime/tests/web_hosting.rs`
- `examples/website/dadl.yaml`
- `crates/dadl-cli/tests/site_build_cli.rs`
- `docs/site.md`, `docs/devtools.md`, `docs/runtime.md`, `docs/wordmark-plugin.md`,
  `docs/roadmap.md`, `README.md`

## Documentation impact

- `docs/site.md`: `site.not_found` page -> `404.html`, report output.
- `docs/devtools.md`: build output includes `404.html`; static hosting behavior.
- `docs/runtime.md`: `--web-dir` 404 vs SPA fallback.
- `docs/wordmark-plugin.md`: example output includes `404.html`/`assets/site.js` and
  runtime serving note.
- `docs/roadmap.md`: mark static hosting/unknown-route checklist progress.
- `README.md`: note declarative website serving through runtime `--web-dir`.

## Decisions and alternatives

- Use existing static host convention `404.html` rather than runtime route tables or
  server-specific config.
- Keep SPA fallback when no `404.html` exists to avoid breaking web-runtime/studio.
- Use tiny client script in the example not-found page for path-specific copy while
  keeping meaningful static HTML without JS.

## Compatibility, risks, rollback

- Existing site models without `not_found` unchanged; report only adds `404.html` when
  declared.
- Existing SPA hosting unchanged when no `404.html`.
- Risk: `404.html` path collisions -> pre-write duplicate detection/report ordering.
- Rollback: remove `not_found` schema/build, runtime branch, example additions, tests/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `cargo run -q -p dadl-cli -- build examples/website/dadl.yaml --out <temp> --format json`
- `pnpm --dir apps/website test` and build
- `node scripts/check-change-size.mjs`, strict OpenSpec validation, `sdd-state` check
