## ADDED Requirements

### Requirement: Declarative view theme validation

`views.theme` SHALL be optional and accept `mode` (`light`/`dark`/`system`) plus
`tokens` mapping lowercase kebab-case keys to non-empty strings; absent theme MUST be
omitted from canonical JSON and invalid modes/tokens MUST emit `DADL_INVALID_VIEW` at
the offending paths.

#### Scenario: Validate view themes

- **WHEN** a model declares valid theme mode/tokens or invalid mode/token names/values
- **THEN** valid themes normalize/round-trip in canonical JSON and invalid entries emit path-scoped `DADL_INVALID_VIEW` diagnostics

### Requirement: View components and nested sections

`views.components` SHALL define optional named entity-bound display components
(entity/title/description/layout/fields). Form/card pages SHALL accept recursive
`sections` with title/description/layout (`stack`/`grid`/`columns`), fields,
same-entity component references, and nested sections; empty sections/invalid
references/layouts MUST emit `DADL_INVALID_VIEW`.

#### Scenario: Validate components and nested sections

- **WHEN** a model declares a component and nested card/form sections or invalid component/layout/section references
- **THEN** the valid model round-trips components/sections in canonical JSON and invalid cases emit path-scoped diagnostics
