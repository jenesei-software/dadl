## MODIFIED Requirements

### Requirement: Preset, dependency ordering, and lock metadata

The kernel MUST expand preset `includes` and `requires` dependencies transitively,
order plugins deterministically with dependencies before dependents, reject include/
dependency cycles, and compute a deterministic lock hash from resolved plugin ids,
versions, and canonical config values. The kernel MUST NOT register standard or
implicit plugins; only explicitly registered manifests are resolvable.

#### Scenario: Preset expands deterministically

- **WHEN** a model enables a registered preset/manifest with includes and dependencies
- **THEN** resolution includes dependencies before dependents deterministically and yields a stable lock hash across repeated/equivalent models

#### Scenario: Unknown dependency or cycle rejected

- **WHEN** registered plugin manifests form an include/dependency cycle or reference a missing plugin
- **THEN** resolution reports a path-scoped `DADL_INVALID_PLUGIN` diagnostic instead of silently omitting plugins
