# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Docs portal scope** -> assumption: implement structured bilingual docs inside the
  existing platform surfaces (`@dadl/plugin-docs` static build and `apps/website` SPA)
  rather than introducing an external docs framework or new package manager.
- **Locale URL layout** -> assumption: English default stays at `/docs` and `/docs/:slug`;
  Russian lives at `/docs/ru-RU` and `/docs/ru-RU/:slug`, within configured `base_path`.
- **Content scope** -> assumption: mirror every existing repository docs page and the
  README overview symmetrically in `docs/en-US/` and `docs/ru-RU/` with matching slugs,
  including English and Russian versions of the concept page; root `README.md` remains
  the repo entry point and points at both bundles.
- **Navigation structure** -> assumption: use declared grouped navigation by page slug
  in `examples/website/dadl.yaml` and the website docs config, keeping flat files within
  each locale directory (`docs/en-US/`, `docs/ru-RU/`) and existing slugs/URL
  compatibility.
- **Static search/diagram implementation** -> assumption: generate a local client-side
  search index/script and Mermaid container with source fallback; no new backend/search
  service or server-side Mermaid renderer.
- **Front matter scope** -> assumption: only optional `title`, `seoTitle`, and
  `description` front matter keys are supported; H1/first-paragraph fallback remains.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Future locales beyond English/Russian | UI label map/generalization | Built-in EN/RU labels; additional codes fall back to English labels | maintainers |
| Visual pixel comparison for docs | Regression depth | Existing DOM/CSS parity covers selectors/links/metadata; pixel diff remains Q-02 | maintainers |
| Deployment plan for GitHub Pages | Live docs hosting | Existing Pages workflow policy remains; static `dist-site` output works with any host | maintainers |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
