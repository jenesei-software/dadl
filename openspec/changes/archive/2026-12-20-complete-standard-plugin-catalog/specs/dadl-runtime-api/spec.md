## ADDED Requirements

### Requirement: Runtime plugin capability gating

Runtime startup SHALL validate that the model enables plugins providing its required
capabilities: model-section plugins, `@dadl/plugin-runtime-http` for feature-bearing
models, `@dadl/plugin-web-runtime` for views, and the plugin matching
`StoragePort::provider_ids()` when advertised. Missing plugins MUST fail startup with
a configuration error naming the plugin; bare envelope models remain accepted.

#### Scenario: Missing runtime/storage plugin rejected

- **WHEN** runtime starts with a model enabling only `@dadl/plugin-data-core` (entities) and an in-memory adapter
- **THEN** startup fails with a configuration error naming missing `@dadl/plugin-runtime-http`/storage plugin, while `@dadl/preset-app` starts successfully
