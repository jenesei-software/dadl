## Why

Plugin-first migration gap (P-03): standard app plugins only supplied manifests and
section gates while analyzer hardcoded entities/permissions/workflows/views validation
and computed-field validation and ran them even for disabled capabilities.

## What Changes

- Add shared `dadl-analyzer-support` crate with generic analysis context/helpers
  (diagnostics, app metadata validation, field type/default/target/value helpers, date
  parsing, computed type environment helpers).
- Extend kernel `Plugin` with `compile_section(section, root, model, diagnostics) ->
  Option<SectionContribution>` and `validate_model(model, diagnostics)` hooks.
- Move entities/fields normalization to `@dadl/plugin-data-core`, permissions to
  `@dadl/plugin-permissions`, workflows to `@dadl/plugin-workflows`, views to
  `@dadl/plugin-views`, and computed-field validation to `data-core` plugin hooks;
  analyzer orchestrates version/application/plugin gating and applies contributions
  in dependency order.
- Disabled capabilities no longer run hardcoded section validation; custom plugins can
  contribute/validate sections through kernel hooks. Keep existing diagnostic codes and
  model output compatible.

## Capabilities

- `dadl-plugin-kernel` (modified): section compilation/model validation hooks and
  `SectionContribution`.
- `dadl-standard-plugins` (modified): standard feature analysis moved into plugin
  implementations.

## Assumptions

- Section compile order is entities -> permissions -> workflows -> views so dependent
  validators see normalized earlier sections.
- `validate_model` runs for every resolved plugin after all sections are compiled
  (data-core checks computed expressions/cycles); `validate_section` hooks for
  site/docs/wordmark/custom plugins remain unchanged.
