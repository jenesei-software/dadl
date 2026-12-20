# dadl-standard-plugins Specification

## Purpose
Define the extracted standard DADL plugin package: standard capability manifests,
`@dadl/preset-app`, and registry construction independent of the bare kernel.

## Requirements

### Requirement: Standard plugin package manifests and preset

`dadl-standard-plugins` SHALL provide `@dadl/plugin-data-core` (`entities`),
`@dadl/plugin-permissions` (`permissions`), `@dadl/plugin-workflows` (`workflows`),
`@dadl/plugin-views` (`views`), and `@dadl/preset-app` including the four, exposed
through `standard_manifests()` and `standard_registry()`. Analyzer and CLI MUST use
this package's registry for standard model validation/metadata; custom registries MUST
still be accepted by kernel/analyzer APIs.

#### Scenario: Standard registry preserves application behavior

- **WHEN** analyzer or CLI resolves a model declaring `@dadl/preset-app` using the standard package registry
- **THEN** the four standard capabilities resolve in the same deterministic order/lock hash and existing app examples validate as before

#### Scenario: Bare kernel has no standard plugins

- **WHEN** a model declaring `@dadl/preset-app` is resolved against an empty kernel registry
- **THEN** resolution fails with `DADL_UNKNOWN_PLUGIN` instead of implicitly providing standard plugins

#### Scenario: Custom registry resolution works

- **WHEN** a caller registers custom manifests or passes a custom registry to analyzer checks
- **THEN** only those manifests/capabilities are available and gating/diagnostics follow them

### Requirement: Standard plugin feature analysis ownership

`@dadl/plugin-data-core` SHALL normalize entities/fields and validate computed
expressions/cycles; `@dadl/plugin-permissions` SHALL normalize/validate permissions;
`@dadl/plugin-workflows` SHALL normalize/validate workflows; `@dadl/plugin-views` SHALL
normalize/validate views. `standard_registry()` MUST register these implementations
through kernel plugin hooks, using shared `dadl-analyzer-support` helpers.

#### Scenario: Standard plugins preserve application model normalization

- **WHEN** existing standard app documents are checked with the standard registry
- **THEN** diagnostics, explicit ids, constraints, expressions, permissions, workflows, and views match previous behavior and tests pass

#### Scenario: Plugin hook error propagation

- **WHEN** standard plugin analysis reports invalid entities/permissions/workflows/views/computed expressions
- **THEN** diagnostics are included in `CheckResult` with their stable codes/paths and model is only returned when valid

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
