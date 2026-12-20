## Goal

Support a deployable URL base path (for example `/dadl`) in static site and docs
generation so the generated website works when hosted under a subpath such as a
GitHub project Pages URL, without changing output directory layout.

## Context

The static declarative website currently emits root-absolute URLs (`/docs`,
`/assets/...`, `/site.css`). On `https://<user>.github.io/dadl/` those resolve to the
domain root and break. GitHub Pages sets a project `base_path` (`/dadl`) that the
build needs to apply to emitted URLs, while local/root builds must stay unchanged.

## In scope / out of scope

### In scope

- Optional `site.base_path` configuration in the site plugin with safe absolute path
  validation (for example `/dadl`, `/`, or empty) and default no prefix.
- Rebasing root-relative site output URLs (`href`, `src`, head stylesheet/script URLs,
  component head/body markup) with the effective base path; output files stay relative
  under the output directory.
- Docs plugin URL base path support inherited from `site.base_path` or a build override:
  docs page asset/search/link/language-switch/landing URLs prefixed while output paths
  remain `{docs.base_path}/...`.
- CLI `dadl build --base-path <PATH>` override applied to both site and docs generation,
  failing before writes on invalid base paths.
- GitHub Pages workflow reordered so `actions/configure-pages` output `base_path` is
  passed to `dadl build --base-path`; docs/README updates for subpath hosting.

### Out of scope

- Base-path support for the React/Vite website, web runtime, or Studio SPA bundles.
- Changing site `routes` or docs `base_path` output directory semantics.
- Rewriting arbitrary URLs inside inline JS/CSS asset contents or external URLs.

## Acceptance criteria

- [ ] `site.base_path` and `--base-path` accept safe absolute prefixes and normalize
      trailing slash/root forms; invalid values fail with path-scoped diagnostics
      before any output writes.
- [ ] A site built with base path `/dadl` emits `index.html`/`docs/...` output files
      unchanged while root-relative links/assets/head/component URLs are prefixed with
      `/dadl`.
- [ ] Docs pages built with effective base path `/dadl` keep `docs/...` output paths
      and prefix CSS/JS, sidebar/TOC links, internal `.md` rewrites, language switch,
      search index URLs, metadata URLs, and landing/brand links.
- [ ] `dadl build --base-path /dadl` overrides model settings for both site and docs;
      without a base path existing outputs remain byte-compatible at root-relative
      URLs.
- [ ] Website Pages workflow builds using `configure-pages` `base_path` and produces
      working project-subpath links; docs/tests cover the behavior.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dadl-site-html-plugin`: optional `site.base_path`, URL rebasing for site output,
  component markup/head URLs, and CLI `--base-path` override/validation.
- `dadl-docs-plugin`: effective site base path (from `site.base_path` or override)
  applied to docs URLs/assets/search/metadata while preserving output paths.

## Assumptions

- `site.base_path` is a URL prefix only; output file paths remain based on `routes`
  and `docs.base_path` (for example `/dadl` deploy + `/docs` docs -> `docs/index.html`
  with `/dadl/docs/` URLs).
- `/dadl/` normalizes to `/dadl`; `/` or empty means no prefix; URLs starting with
  `//`, schemes, `#`, or relative paths are not rewritten.
- The CLI override takes precedence over the model value for both plugins in one build.
- GitHub Pages passes its `configure-pages` `base_path` output (for example `/dadl` or
  empty) via `--base-path`; Pages enablement remains a repository setting.
