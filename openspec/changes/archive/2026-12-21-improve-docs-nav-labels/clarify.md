# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Front matter key name** -> assumption: accept `navTitle` and `nav_title`, matching
  existing `seoTitle`/`seo_title` handling.
- **Scope of override** -> assumption: sidebar/navigation labels only; page titles,
  metadata, H1, TOC, and search results keep full titles.
- **Missing/empty value** -> assumption: fall back to the document title.
- **Label wording** -> assumption: concise English and Russian labels chosen for all
  bundled docs pages, including localized overview.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Per-navigation-item labels in docs model config | Advanced customization | Out of scope; front matter covers per-document labels | maintainers |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
