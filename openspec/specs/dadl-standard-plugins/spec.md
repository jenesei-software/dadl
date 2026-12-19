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
