# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Breakpoint/drawer style** -> assumption: keep 760px mobile breakpoint; sidebar is a
  fixed full-height drawer below sticky topbar, hidden by default on mobile; desktop
  grid unchanged.
- **Labels** -> assumption: built-in localized `Menu`/`Меню` label; locale labels remain
  `EN-US`/`RU-RU` with `white-space: nowrap`.
- **Closing behavior** -> assumption: click toggle, Escape, and SPA route/locale change
  close the drawer; static navigation reloads pages so toggle/Escape suffice.
- **Scope** -> assumption: update both docs plugin and React website; mobile-only CSS;
  no desktop/nav content changes.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Swipe gesture closing | UX enhancement | Not required; toggle/Escape/navigation close | maintainers |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
