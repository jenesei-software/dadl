# Plan

## Approach

Add optional `site.base_path` parsing/normalization to the site plugin and an optional
`--base-path` CLI override threaded into both plugins. Normalize safe absolute prefixes
to `/dadl` (or empty for none/`/`), reject unsafe values before writes, and rebase only
root-relative `href`/`src` URLs in generated HTML (head stylesheets/scripts, element
attributes, component head/body markup) while keeping all output file paths relative to
the build directory.

In the docs plugin, compute an effective site prefix from the CLI override or
`site.base_path` in the parsed document. Prefix docs page CSS/JS URLs, brand/landing
links, locale/sidebar/topnav/language-switch URLs, rewritten `.md` links, metadata
URLs, and generated search index URLs while keeping output paths based on
`docs.base_path` (`docs/...`).

Update the GitHub Pages workflow to run `actions/configure-pages@v5` first and pass
`steps.pages.outputs.base_path` to `cargo run -p dadl-cli -- build ... --base-path`.
Document the configuration/CLI behavior and update tests/verification.

## Affected files and modules

- `crates/dadl-plugin-site/src/site.rs` and `lib.rs`: `site.base_path` parsing/validation,
  effective base path override, URL rebasing for site pages/head/components, tests.
- `crates/dadl-plugin-docs/src/docs.rs` and `lib.rs`: site prefix resolution from model
  or override, docs URL/asset/search rebasing, tests.
- `crates/dadl-cli/src/main.rs` and `crates/dadl-cli/tests/site_build_cli.rs`: build
  `--base-path` flag threaded to site/docs, tests for config/override/invalid paths.
- `.github/workflows/website-pages.yml`: configure-pages output `base_path` -> build
  `--base-path`.
- `examples/website/dadl.yaml`: optional commented `site.base_path` hint and not-found
  script compatible with prefixed docs paths.
- Docs/README updates in both locale bundles and root README.

## Documentation impact

- Update `README.md` (website static build/Pages section) with `site.base_path` and
  `--base-path` usage, Pages workflow behavior, and subpath hosting no longer requiring
  a domain root.
- Update `docs/en-US/site.md` and `docs/ru-RU/site.md` with `site.base_path` validation,
  URL rebasing rules, and CLI `--base-path`.
- Update `docs/en-US/docs-plugin.md` and `docs/ru-RU/docs-plugin.md` describing inherited
  site base path / override and output-vs-URL behavior.
- Update `docs/en-US/devtools.md` / `docs/ru-RU/devtools.md` build command flags if
  needed and `docs/en-US/roadmap.md` / `docs/ru-RU/roadmap.md` status note.

## Decisions and alternatives

- Use `site.base_path` plus CLI override instead of changing `docs.base_path` semantics;
  separation keeps output directory layout stable and lets Pages pass its own base path.
- Rebase HTML URL attributes centrally in the site plugin instead of requiring every
  component plugin to know the deployment base path (wordmark component stays
  unchanged).
- Reject unsafe base path values with the existing site/docs diagnostic families rather
  than silently normalizing traversal/query/wildcard input.

## Compatibility, risks, and rollback

- Defaults preserve exact existing output when no base path is configured (empty
  prefix); existing parity/CLI tests remain valid.
- Component/head markup rewriting is conservative (`href`/`src` only starting with one
  `/`); inline CSS/JS asset content is not rewritten. Rollback is confined to site/docs
  plugins, CLI flag, workflow, and docs.
- Passing empty `configure-pages` output as `--base-path ""` must normalize to no
  prefix.

## Open assumptions

- See `clarify.md`: site.base_path is a URL prefix only; docs output paths unchanged;
  SPA apps base-path support remains out of scope.

## Verification

- `cargo test -p dadl-plugin-site`, `cargo test -p dadl-plugin-docs`, and
  `cargo test -p dadl-cli --test site_build_cli`.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  and `cargo test --workspace`.
- `pnpm --dir apps/website test`, `pnpm website:parity`, and `pnpm --dir apps/website build`
  (existing root builds remain unchanged).
- OpenSpec strict validate/archive, `sdd-state check`, and `check-change-size`.
