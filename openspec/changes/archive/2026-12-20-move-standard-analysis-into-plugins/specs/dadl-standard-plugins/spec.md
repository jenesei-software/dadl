## ADDED Requirements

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
