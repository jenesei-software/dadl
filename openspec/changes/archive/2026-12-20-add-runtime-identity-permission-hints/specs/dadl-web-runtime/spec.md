## ADDED Requirements

### Requirement: Web runtime role and action permission hints

Web runtime SHALL fetch `GET /api/auth/me` when actor/token credentials change, show a
top-bar role hint when permissions are enabled, and apply advisory action hints:
table/card/form create/view/edit/delete buttons whose mapped static permission is
denied MUST be disabled with a descriptive `title` and a visible hint summary, while
unavailable identity responses or models without permissions keep existing behavior.

#### Scenario: Permissions show role badge, hints, and disabled actions

- **WHEN** a permissions-enabled model loads with an authenticated role denied some actions or identity is unavailable
- **THEN** the role badge and visible denied-action hints render, denied buttons are disabled with titles, allowed actions remain enabled, and unavailable identity leaves buttons unchanged
