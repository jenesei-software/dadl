## MODIFIED Requirements

### Requirement: Permissions model and validation

A document MAY declare optional root `permissions` with required `user_entity`,
`role_field`, `role_name_field`, and `policies`. Actions MAY be role-name lists or
mappings `{roles, where?, fields?}`. Analyzer MUST validate entity/field references,
non-computed reference `role_field`/string-like `role_name_field`, actions/roles, and
`fields` (non-empty unique declared; computed disallowed for create/update); violations
use `DADL_INVALID_PERMISSIONS`.

#### Scenario: Valid permissions declaration

- **WHEN** a model declares permissions with existing user/role fields, valid policies, rule mappings, conditions, and field lists
- **THEN** analysis succeeds and the normalized model contains the permissions configuration

#### Scenario: Invalid permissions configuration

- **WHEN** `permissions` has unknown entities/fields/properties, bad role references, unknown actions, empty/duplicate roles, or invalid condition/field rules
- **THEN** validation fails with path-scoped `DADL_INVALID_PERMISSIONS` diagnostics

## ADDED Requirements

### Requirement: Policy condition and field list validation

Policy rule `where` MUST be a non-empty Boolean expression compiled against a policy
environment containing stored entity fields, reference fields with `id` and target
stored fields, `actor {id, role}`, and `record_id`; `where` MUST be rejected on
`create`. Policy `fields` MUST list declared fields uniquely and non-emptily, rejecting
computed fields on `create`/`update`. Violations report `DADL_INVALID_PERMISSIONS`.

#### Scenario: Valid policy condition and field rules

- **WHEN** read/update rules declare Boolean expressions using fields, reference ids, and actor role plus declared field lists
- **THEN** analysis succeeds and preserves `roles`, `where`, and `fields` in the normalized model

#### Scenario: Invalid policy condition or field rules

- **WHEN** a rule uses a non-Boolean/invalid `where`, declares `where` on create, duplicates/omits/unknowns fields, or lists computed write fields or empty field/role lists
- **THEN** validation fails with path-scoped `DADL_INVALID_PERMISSIONS` diagnostics
