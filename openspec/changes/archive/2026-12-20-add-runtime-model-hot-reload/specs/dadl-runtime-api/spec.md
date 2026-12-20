## ADDED Requirements

### Requirement: Runtime model hot reload

`Runtime` SHALL expose `reload_model(model)` that skips identical canonical content,
otherwise bumps target version (`active.version + 1`), plans/applies schema changes
using stored backfill/destructive options, rebuilds computed runtimes, and atomically
swaps active runtime model/computed state. Errors MUST leave previous state serving.

#### Scenario: Reload updates model and computed behavior

- **WHEN** a running runtime reloads a changed model (new computed expression or schema-compatible changes)
- **THEN** `/api/model` reports the new version/model and subsequent reads evaluate updated computed fields without restart, while failures keep prior model/version

### Requirement: Model file watcher

When `model_watch_path` and a non-zero interval are configured (CLI `--watch-model`,
`--watch-model-interval-seconds`, env vars; `dadl dev --watch`), runtime SHALL poll the
model file, ignore unchanged or invalid content, and reload valid changed content
using `reload_model`. The background task MUST stop when runtime state is dropped.

#### Scenario: Editing model file hot reloads runtime

- **WHEN** a runtime starts with a watched model file, then the file is rewritten with a valid changed model
- **THEN** within the poll interval `/api/model` and record computed values reflect the new model without restarting the process
