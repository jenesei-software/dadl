# dadl-view-definitions Specification

## Purpose

Define declarative DADL UI views: navigation, table/form/card pages, filters, actions,
and conditional visibility validated against the Application Model for rendering by the
web runtime.

## Requirements

### Requirement: Views pages and field references

A document MAY declare an optional root `views` mapping with required `default`,
`navigation`, and `pages`. Pages MUST have valid names, a `type` of `table`, `form`, or
`card`, an existing `entity`, a non-empty `title`, and type-appropriate `columns` or
`fields`. Referenced fields MUST exist; display fields MAY be computed, while form
fields and filters MUST be stored non-computed fields. Violations MUST report
path-scoped `DADL_INVALID_VIEW` diagnostics.

#### Scenario: Valid table form and card views

- **WHEN** a document declares table, form, and card pages with existing entities, fields, labels, and titles
- **THEN** analysis succeeds and the normalized model preserves pages, field order, and optional labels

#### Scenario: Invalid page or field reference

- **WHEN** a page uses an unknown entity/field, computed field in a form or filter, unknown type, missing title, or malformed page properties
- **THEN** validation fails with path-scoped `DADL_INVALID_VIEW` diagnostics

### Requirement: Navigation and actions validation

`views.default` and each `views.navigation` item MUST reference a declared page;
navigation items require non-empty labels. View actions MUST use kinds `create`,
`view`, `edit`, `delete`, or `back`; `create`/`edit` MUST target a form page for the
same entity, `view` MUST target a card page for the same entity, and `delete` MUST NOT
declare a target view. Invalid references MUST report `DADL_INVALID_VIEW`.

#### Scenario: Valid navigation and action targets

- **WHEN** default/navigation reference declared pages and create/edit/view actions target matching form/card pages for the page entity
- **THEN** analysis succeeds and preserves navigation labels and action definitions

#### Scenario: Invalid navigation or action target

- **WHEN** default/navigation reference unknown pages, a page id is invalid, or an action kind/target is invalid or targets the wrong page type/entity
- **THEN** validation fails with path-scoped `DADL_INVALID_VIEW` diagnostics

### Requirement: Filters and conditional visibility

Table filters MUST reference stored fields with optional non-empty unique operator
lists from `eq/ne/lt/lte/gt/gte/in/isnull` (default `[eq, ne]`). Elements MAY declare
`visible_when` with an existing field, supported operator, and type-compatible literal
value (list for `in`, optional boolean for `isnull`, enum values listed). Invalid
conditions MUST report `DADL_INVALID_VIEW`.

#### Scenario: Valid filters and visible_when conditions

- **WHEN** filters declare operators and columns/fields/actions declare typed `visible_when` conditions including `in` and `isnull`
- **THEN** analysis succeeds and normalizes operators and condition values in canonical JSON

#### Scenario: Invalid filter or condition

- **WHEN** a filter uses unknown/duplicate/empty operators or a condition uses unknown field/op or wrong-typed value
- **THEN** validation fails with path-scoped `DADL_INVALID_VIEW` diagnostics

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
