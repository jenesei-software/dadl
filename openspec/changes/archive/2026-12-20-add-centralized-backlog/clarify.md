# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Storage format** -> assumption: `docs/backlog.json` (JSON) so Node tooling needs no
  new package dependency and parsing is deterministic.
- **Localization shape** -> assumption: English/Russian values live side by side in the
  same canonical item (`title.en`/`title.ru`, `notes.en`/`notes.ru`); statuses are
  language-neutral codes.
- **Generated docs** -> assumption: `docs/en-US/roadmap.md` and
  `docs/ru-RU/roadmap.md` stay committed generated Markdown so the existing docs
  bundle/website parity remains unchanged; the drift check runs in CI.
- **Historical content** -> assumption: the completed declarative landing checklist is
  historical context already captured by P-06 and docs; the generated roadmap page
  uses the canonical snapshot + backlog sections + next step.
- **Current backlog additions** -> assumption: add P-09 (plugin version contracts/ABI)
  and P-10 (plugin lockfile) as planned items now, before implementing those changes.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Future external tracker (GitHub Issues) | Sync source | Out of scope; canonical JSON can be exported/synced later | maintainers |
| Item-level translations authored elsewhere | Translation workflow | Both locales maintained in backlog JSON; generated pages updated via `backlog:render` | maintainers |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
