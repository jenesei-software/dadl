## Why

D-05: backfill/destructive migration options currently exist only in library startup;
operators need an explicit CLI workflow to preview planned schema changes and apply
migrations/backfills with ownership outside server startup.

## What Changes

- Add `dadl migrate <model>` with `--database-url`, `--app-id`, `--dry-run`,
  `--allow-destructive`, repeatable `--backfill entity.field=value`, `--format
  human|json`, and shared database pool/TLS options.
- Compute planner diff against PostgreSQL active model: identical content reports
  up-to-date; changed model bumps target version, applies `SchemaPlanner::
  plan_with_backfills`; dry-run prints plan/changes without applying; apply records
  migration and returns applied status/hash.
- Parse scalar backfill values (bool/int/JSON-quoted string/bare string) into
  `DataValue`; invalid specs/connection/apply errors exit 1 with diagnostics/errors.
- Add PostgreSQL-backed CLI test, docs (`docs/devtools.md`, `docs/runtime.md`,
  `docs/roadmap.md`) updates.

## Capabilities

- `dadl-devtools` (added): schema migration preview/apply CLI workflow.

## Assumptions

- `--backfill` keys use planner key `<entity>.<field>`; values are scalar (strings,
  booleans, integers, JSON-quoted strings); applies only to required-field backfills.
- Identical active model (ignoring version) is a no-op success with `up_to_date: true`.
- Destructive plan without `--allow-destructive` fails without applying; dry-run never
  writes.
