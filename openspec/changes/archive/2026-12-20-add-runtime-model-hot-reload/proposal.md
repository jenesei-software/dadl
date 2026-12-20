## Why

X-02 remaining gap: runtime model watcher/hot reload. `dadl-runtime` only syncs the
model at startup; long-running dev servers require restart for model changes.

## What Changes

- Add `Runtime::reload_model(&self, model)` that compares canonical content, plans/applies
  schema migrations against active storage, rebuilds computed runtimes, and atomically
  swaps runtime model/computed state (version bump active+1); storage options
  (allow_destructive/backfills) retained for reloads.
- Store runtime model/computed behind std RwLock<Arc<...>>, expose model snapshots and
  computed runtimes; update handlers/tests for snapshot access.
- Add model file watcher task (weak runtime ref; configurable path/interval, default
  1s) polling file contents, parsing valid changed models and invoking reload_model;
  invalid/partially-written files are ignored until next change.
- Add runtime CLI `--watch-model`/`--watch-model-interval-seconds` (env
  `DADL_WATCH_MODEL`/`DADL_WATCH_MODEL_INTERVAL_SECONDS`) and `dadl dev --watch`;
  add runtime API/watcher tests and docs/roadmap.

## Capabilities

- `dadl-runtime-api` (modified): model hot reload/watcher.

## Assumptions

- Reload uses the same standard analyzer/registry as `load_model`; external plugin
  directories are not passed to the watcher (use model sections compatible with standard
  registry or restart with `--plugin-dir` build tooling).
- Watcher polls file text on an interval (default 1s) rather than OS file events;
  schema changes require allow_destructive/backfill options or fail reload and retain
  the previous model.
