# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Base path config shape** -> assumption: add optional `site.base_path`; docs keeps its
  own `base_path` mount/output path and inherits the site base prefix automatically.
- **CLI override** -> assumption: add `dadl build --base-path <PATH>` applied to both
  site and docs generation; empty or `/` means no prefix, trailing slash normalizes.
- **URL rewriting scope** -> assumption: rewrite root-relative `href`/`src` attributes
  and head stylesheet/script URLs in generated HTML, including component output; leave
  external/protocol-relative/relative URLs and inline asset content untouched.
- **Deployment wiring** -> assumption: Website Pages workflow runs `configure-pages`
  before the build and passes its `base_path` output via `--base-path`; repository
  Pages enablement remains an external setting.
- **SPA scope** -> assumption: Vite React website/web-runtime/Studio base-path support
  is out of scope for this change; the GitHub Pages workflow deploys the declarative
  static site.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Future Vite SPA subpath deploy | Dev/staging SPA hosting | Not needed for static Pages workflow; can reuse documented pattern later | maintainers |
| Trailing slash variants for base_path | Config ergonomics | Normalize `/dadl/` to `/dadl`; `/`/empty = no prefix | maintainers |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
