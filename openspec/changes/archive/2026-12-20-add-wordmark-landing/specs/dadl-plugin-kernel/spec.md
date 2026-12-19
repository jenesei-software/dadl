## ADDED Requirements

### Requirement: Plugin component render hook

The kernel SHALL expose `ComponentRender` (`html`, `head_html`, `assets`) and
`ComponentAsset` (`path`, `content`) plus a default-no-op `Plugin::render_component`
hook. `PluginRegistry::render_component(component, props)` MUST dispatch to registered
plugin implementations and return the first renderer result/error deterministically.

#### Scenario: Component plugin supplies markup, head, and assets

- **WHEN** a plugin implements `render_component` for its component name and the registry dispatches that component
- **THEN** the kernel returns the plugin's HTML/head/assets and no result for unknown or unhandled components

#### Scenario: Component renderer error propagates

- **WHEN** a component plugin returns a diagnostic/error for invalid props during rendering
- **THEN** the registry returns that error to the caller instead of silent fallback
