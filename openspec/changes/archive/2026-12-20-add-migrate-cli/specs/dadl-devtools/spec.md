## ADDED Requirements

### Requirement: Schema migration preview and apply CLI

The CLI SHALL provide `dadl migrate <model>` with `--database-url`, `--app-id`,
`--dry-run`, `--allow-destructive`, repeatable `--backfill entity.field=value`,
`--format human|json`, and database pool/TLS options. It MUST plan against the active
PostgreSQL model, report no-op for identical content, emit plan changes/hash without
applying on dry-run, and apply with backfill/destructive options on normal runs,
returning non-zero on invalid input/connection/apply errors.

#### Scenario: Dry-run previews planned changes

- **WHEN** `dadl migrate model --dry-run` runs against a database with an active/different model
- **THEN** it prints the plan/changes and `applied: false`, leaving schema/migrations unchanged

#### Scenario: Apply and backfill update active model

- **WHEN** `dadl migrate model --backfill entity.field=value` runs for a changed model
- **THEN** the plan is applied with the fill value, migration history records it, and output reports applied status/hash/version

#### Scenario: Destructive and no-op safety

- **WHEN** a changed model requires destructive changes without `--allow-destructive`, or matches the active model
- **THEN** destructive apply exits non-zero without mutating, while identical content succeeds as up-to-date no-op
