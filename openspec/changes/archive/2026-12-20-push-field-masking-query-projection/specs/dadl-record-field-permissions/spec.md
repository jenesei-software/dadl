## ADDED Requirements

### Requirement: Runtime list/query field projection

Runtime list/query MUST compute a storage `Query` projection from the read `fields`
allowlist plus root stored fields referenced by computed expressions, pass it to
storage, and still mask response stored/computed maps to allowed fields. Disallowed
stored fields MUST NOT be requested from storage unless needed as computed
dependencies; computed values using those hidden dependencies MUST evaluate correctly.

#### Scenario: List/query pushes field projection and preserves computed output

- **WHEN** a permissions-enabled client lists/queries records with a read `fields` allowlist and computed fields depending on stored fields
- **THEN** storage receives a projection with allowed stored fields and computed dependency roots (excluding unrelated hidden fields), responses omit disallowed stored/computed fields, and allowed computed values are correct
