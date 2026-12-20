## ADDED Requirements

### Requirement: Record history UI and CSV download

The web runtime card page SHALL provide a History action that fetches record history
via `GET /api/entities/{entity}/{id}/history`, renders chronological transition rows
(from, to, actor, occurred_at), and an Export CSV action that requests
`?format=csv` with the same credentials and downloads the CSV payload. Loading and
API errors MUST be surfaced in the page without breaking record display.

#### Scenario: Card page shows transition history

- **WHEN** a user opens a record card and activates History
- **THEN** the UI requests the history endpoint with current credentials and displays transition rows including from/to states and actor/timestamp

#### Scenario: Export CSV downloads authenticated payload

- **WHEN** a user activates Export CSV on the card page
- **THEN** the UI requests `?format=csv` with the current Authorization/actor credential and saves the returned CSV as a file while surfacing errors on failure
