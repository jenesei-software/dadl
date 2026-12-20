## ADDED Requirements

### Requirement: Model section compilation and validation hooks

The kernel `Plugin` trait SHALL expose default-no-op `compile_section(section, root,
model, diagnostics) -> Option<SectionContribution>` and `validate_model(model,
diagnostics)` hooks, where `SectionContribution` carries normalized entities,
permissions, workflows, or views models. The analyzer MUST call enabled providers'
hooks for declared sections in dependency order and apply contributions instead of
hardcoded section validators.

#### Scenario: Enabled plugin owns section normalization

- **WHEN** a model enables standard plugins and declares entities, permissions, workflows, views, or computed fields
- **THEN** the corresponding plugin's segment/model hook performs validation/normalization, preserving existing diagnostics and normalized model output

#### Scenario: Disabled capability is not validated

- **WHEN** a model declares entities without enabling the data-core plugin
- **THEN** only `DADL_MISSING_CAPABILITY` gating occurs and no data-core parser/validator hook runs
