## ADDED Requirements

### Requirement: Studio interactive schema migration panel

Studio SHALL provide a Schema migrations panel with backfill JSON input,
allow-destructive checkbox, and Preview migration/Apply migration actions calling
`/api/dev/migrate/preview|apply`. It MUST validate backfill JSON locally, show
up-to-date or plan version/hash/changes with destructive warnings, and disable Apply
until a matching preview exists plus destructive opt-in when needed.

#### Scenario: Studio previews and applies a migration

- **WHEN** a user previews a changed model with backfill JSON and then applies it with destructive opt-in when required
- **THEN** Studio shows the plan changes/hash, sends matching source/format/backfills/allow_destructive payloads, and reports applied/up-to-date status and migration details

#### Scenario: Studio rejects invalid backfill JSON locally

- **WHEN** the backfill input is malformed JSON or not an object
- **THEN** Studio shows a local validation error without calling migration endpoints
