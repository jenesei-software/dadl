## Why

D-05 follow-up: schema migrations/backfills are available through `dadl migrate`
CLI, but interactive Studio users cannot preview or apply plans against the running
runtime/storage with backfill/destructive options.

## What Changes

- Add runtime dev endpoints `POST /api/dev/migrate/preview` and
  `POST /api/dev/migrate/apply`: validate source, compare against storage active
  schema, build deterministic plan JSON (`SchemaPlan::to_json`), support JSON
  backfill values and explicit destructive opt-in, reject app-id mismatches and
  invalid inputs, apply via storage plan + swap model/computed snapshots, return
  applied/up-to-date status and migration record.
- Add a Studio "Schema migrations" panel: backfill JSON input, destructive checkbox,
  Preview and Apply buttons, plan change list/status/warnings, local JSON validation,
  apply disabled until matching preview and destructive opt-in when needed.
- Add runtime dev API tests (preview/up-to-date/backfill apply/destructive guard/app
  mismatch) and Studio UI tests; update docs and roadmap.

## Capabilities

- `dadl-dev-api` (modified): migration preview/apply dev endpoints.
- `dadl-studio` (modified): interactive migration panel.

## Assumptions

- Dev endpoints remain disabled unless `--dev-endpoints` and protected by optional
  `--dev-token`; they act on the runtime's configured storage/app schema.
- Backfill values from Studio JSON map to typed logical `DataValue`s (null/bool/int/
  decimal string/string); model application id must match the running runtime.

## Non-goals

- Multi-file workspace/LSP/breakpoint debugger (X-01), arbitrary remote database
  connection settings in the browser.
