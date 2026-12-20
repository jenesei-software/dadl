## Why

Plugin-first migration remaining gap: standard plugin catalog only covered model
sections; runtime/storage/HTTP/web-runtime were implicit built-ins, and normalized
models did not record enabled plugins/lock so runtime could not validate capabilities.

## What Changes

- Add standard plugin manifests/implementations for `@dadl/plugin-storage-memory`,
  `@dadl/plugin-storage-postgres`, `@dadl/plugin-runtime-http`, and
  `@dadl/plugin-web-runtime` with `providers` capability descriptors
  (`storage:memory`, `storage:postgres`, `runtime:http`, `web-runtime:spa`); include
  them in `@dadl/preset-app`, standard registry, manifests list, and CLI listing.
- Add `plugins`/`plugin_lock` fields to `ApplicationModel` (omitted when empty/None),
  populated by analyzer from resolved plugins so canonical content/lock changes are
  tracked and persisted with model versions.
- Add `StoragePort::provider_ids()` (empty default; memory/postgres provide their
  provider ids); runtime startup validates model feature capabilities plus runtime-http,
  web-runtime (when views exist), and matching storage adapter plugin are enabled.
- Update all model literals/tests, add catalog and runtime capability tests, docs/roadmap.

## Capabilities

- `dadl-standard-plugins` (modified): full standard plugin catalog and preset.
- `dadl-runtime-api` (modified): runtime plugin capability gating.
- `dadl-plugin-kernel` (modified): providers capability metadata and model plugin
  metadata contract.

## Assumptions

- `ApplicationModel.plugins` stores deterministic resolved plugin ids and
  `plugin_lock` the lock hash; both omit when absent so programmatic/legacy empty models
  keep prior canonical JSON.
- Runtime requires data-core/permissions/workflows/views plugins for the corresponding
  non-empty features, runtime-http for feature-bearing models, web-runtime whenever
  views are declared, and the adapter's provider plugin when adapter advertises one.
  Bare envelope models remain startable in unit tests unless features are declared.
- Runtime feature implementations remain in the existing Rust crates (static in-repo
  plugin tier); catalog/gating makes capabilities explicit and reject missing plugins.
