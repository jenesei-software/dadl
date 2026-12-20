## ADDED Requirements

### Requirement: Dev migration preview endpoint

Runtime SHALL expose `POST /api/dev/migrate/preview` with `{source, format?,
backfills?}` returning `{valid, diagnostics, up_to_date, active_version, migrations,
plan}`. Preview MUST NOT mutate storage and MUST report up-to-date or a deterministic
plan against active storage with JSON scalar backfills.

#### Scenario: Preview a backfill migration

- **WHEN** a client previews a changed model adding a required field with a backfill value
- **THEN** preview returns a deterministic plan with the fill_with transformation without mutating runtime model/storage

### Requirement: Dev migration apply endpoint

Runtime SHALL expose `POST /api/dev/migrate/apply` with `{source, format?,
backfills?, allow_destructive?}` returning preview fields plus `{applied, migration}`.
Apply MUST enforce app-id match, required plugins, and destructive opt-in, apply via
storage, swap model/computed snapshots, and return 400 errors for invalid requests.

#### Scenario: Apply backfill and safety guards

- **WHEN** a client applies a matching changed model with backfill or destructive changes or a mismatched app id
- **THEN** valid apply updates active version/model and returns the migration record, destructive requires opt-in without mutation, matching content is a no-op, and app mismatch returns 400
