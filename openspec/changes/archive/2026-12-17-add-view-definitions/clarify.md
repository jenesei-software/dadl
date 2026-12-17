# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Root shape** -> decision: optional `views` with `default` (page id), `navigation` (`label`, `view`), and `pages` mapping id -> page.
- **Page types** -> decision: `table` (`columns`, optional `filters`, optional `actions`), `form` (`fields`, optional `submit_label`/`cancel_view`), `card` (`fields`, optional `actions`); pages require existing `entity` and non-empty `title`.
- **Field references** -> decision: table/card display fields may be stored or computed; form fields and filters MUST be stored non-computed; `label` optional non-empty string.
- **Actions** -> decision: kinds `create`/`edit` target form page same entity, `view` targets card page same entity, `delete` has no target, `back` may target any page; labels optional.
- **Filters** -> decision: filter entry `{field, label?, operators?}`; operators from `eq/ne/lt/lte/gt/gte/in/isnull`, default `[eq, ne]`, non-empty unique sequence; stored non-computed fields only.
- **Conditional visibility** -> decision: `visible_when: {field, op, value?}` single typed condition evaluated by the web runtime against record `fields` plus `computed`; `eq/ne/lt/lte/gt/gte` require scalar literal, `in` requires non-empty list, `isnull` optional bool; enum literals validated against values.
- **Normalized JSON** -> decision: views included only when declared; operators normalized (default materialized); condition values use boolean/integer/string/list JSON scalars; canonical ordering deterministic.
- **Example views** -> decision: Issue Tracker pages: issue table with status/title/assignee filters + conditional resolution column/delete action, issue form, issue card, user/role tables and forms.
- **Out of scope** -> decision: React runtime implementation next change, Studio, nested layouts, themes, arbitrary JS/expressions in views deferred.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Studio visual editor | Authoring UI | Stage 9 follow-up | architect |
| Nested/repeatable layouts and themes | Complex UI | Deferred | architect |
| Field/record permission-aware UI visibility | UI auth hints | Backend remains enforcement; UI actions rely on API errors | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
