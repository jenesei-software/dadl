# Tasks

## 1. Implementation

- [x] 1.1 Add `site.base_path` parsing/normalization/validation and base-path-aware URL rebasing (head stylesheets/scripts, element href/src, component head/body markup, not-found) to `crates/dadl-plugin-site/src/site.rs` with build override support; verification: site plugin tests assert `/dadl` prefixes and unchanged output paths/invalid diagnostics.
- [x] 1.2 Add effective site prefix support to `crates/dadl-plugin-docs/src/docs.rs` (`site.base_path` or override) for CSS/JS, brand/landing, sidebar/topnav/language switch, `.md` rewrites, metadata, and search index URLs while preserving output paths; verification: docs plugin tests assert `/dadl/docs/...` URLs and unchanged `docs/...` files.
- [x] 1.3 Add `dadl build --base-path <PATH>` in `crates/dadl-cli/src/main.rs`, thread override into site/docs builds, validate before writes, and extend `site_build_cli` tests for config, override, and invalid base path; verification: CLI tests pass.
- [x] 1.4 Update `.github/workflows/website-pages.yml` to run `configure-pages` before build and pass its `base_path` output via `--base-path`; adjust example `dadl.yaml` comments/not-found script for prefixed paths; verification: workflow config review + declarative build with `/dadl` passes.
- [x] 1.5 Update/add docs and README sections in `README.md`, `docs/en-US/{site,docs-plugin,devtools,roadmap}.md`, and `docs/ru-RU/{site,docs-plugin,devtools,roadmap}.md` for `site.base_path`, `--base-path`, Pages subpath deployment, and URL-vs-output behavior; verification: docs inspections and mirrored docs parity tests.

## 2. Documentation

- [x] 2.1 Update root `README.md` website/static/Pages instructions for `site.base_path`, CLI `--base-path`, and project Pages `configure-pages` base path wiring.
- [x] 2.2 Update both `docs/en-US/` and `docs/ru-RU/` site/docs-plugin/devtools/roadmap docs with equivalent base-path documentation.
- [x] 2.3 Confirm bilingual docs parity/build tests still pass with the updated docs content.

## 3. Verification

- [x] 3.1 Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with PostgreSQL, `cargo test -p dadl-plugin-site`, `cargo test -p dadl-plugin-docs`, `cargo test -p dadl-cli --test site_build_cli`, `pnpm --dir apps/website test`, `pnpm --dir apps/website build`, and `pnpm website:parity`; verification: all pass.
- [x] 3.2 Run `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, `node scripts/sdd-state.mjs check`, and `node scripts/check-change-size.mjs`; verification: all pass.
