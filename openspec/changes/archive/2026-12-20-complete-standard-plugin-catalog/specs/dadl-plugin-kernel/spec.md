## ADDED Requirements

### Requirement: Provider capability metadata and model plugin snapshot

`PluginCapabilities` SHALL support optional `providers` descriptors (`storage:*`,
`runtime:*`, `web-runtime:*`) with manifest builder support. `ApplicationModel` SHALL
store resolved `plugins` ids and optional `plugin_lock` (omitted from canonical JSON
when empty/None), populated by analyzer from kernel resolution.

#### Scenario: Model records resolved plugins and lock

- **WHEN** a document declares `@dadl/preset-app` or explicit standard plugins
- **THEN** normalized `ApplicationModel` contains deterministic resolved plugin ids and lock hash while plugin-free models retain unchanged canonical JSON
