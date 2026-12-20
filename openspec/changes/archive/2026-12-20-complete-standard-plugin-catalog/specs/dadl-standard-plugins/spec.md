## ADDED Requirements

### Requirement: Complete standard runtime plugin catalog

`dadl-standard-plugins` SHALL provide manifests for
`@dadl/plugin-storage-memory` (`storage:memory`),
`@dadl/plugin-storage-postgres` (`storage:postgres`),
`@dadl/plugin-runtime-http` (`runtime:http`), and
`@dadl/plugin-web-runtime` (`web-runtime:spa`) alongside model-section plugins.
`@dadl/preset-app` MUST include all eight standard plugins and `standard_registry()`
MUST register them.

#### Scenario: Standard catalog resolves complete preset

- **WHEN** the standard registry lists manifests or resolves `@dadl/preset-app`
- **THEN** all model/runtime/storage/web standard plugin ids resolve in deterministic order with providers/sections/commands metadata and stable lock hash
