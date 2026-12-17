# dadl-permissions Specification

## Purpose

Define DADL declarative permissions: root configuration, normalized model,
validation diagnostics, and runtime role-based authorization on HTTP endpoints.

## Requirements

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

### Requirement: Runtime actor authentication and authorization

When the active model declares `permissions`, entity endpoints SHALL authenticate
the actor via signed Bearer token subject when token auth is configured, else via
`X-DADL-Actor` user UUID, resolve role via `role_field`/`role_name_field`, and allow
actions listed for that role or `*`. Invalid actors fail 401 `UNAUTHENTICATED`;
missing policy/role mismatch fail 403 `FORBIDDEN`. `/health` and `/api/model` stay open.

#### Scenario: Allowed role action succeeds

- **WHEN** the actor resolves to a role listed in the entity/action policy or policy contains `*`
- **THEN** the endpoint proceeds with normal status and body semantics

#### Scenario: Missing or unknown actor rejected

- **WHEN** the actor credential (Bearer token or `X-DADL-Actor` when token auth is off) is absent, invalid, or references no user record
- **THEN** the endpoint returns 401 `UNAUTHENTICATED` without mutating data

#### Scenario: Forbidden role action rejected

- **WHEN** the actor role is not listed in the entity/action policy or the policy is absent
- **THEN** the endpoint returns 403 `FORBIDDEN` without mutating data

### Requirement: Endpoint action mapping and open-model compatibility

Runtime SHALL enforce `read` for list/read/query endpoints, `create` for insert,
`update` for patch, and `delete` for delete when `permissions` is declared. When the
model omits `permissions`, entity endpoints MUST keep the existing open behavior and
ignore the actor header.

#### Scenario: Endpoint actions map to policies

- **WHEN** an actor calls list, read, query, create, patch, and delete on a policy-controlled model
- **THEN** each call is checked against its mapped policy action

#### Scenario: Models without permissions remain open

- **WHEN** runtime serves a model without a `permissions` section
- **THEN** entity endpoints continue to work without `X-DADL-Actor`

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
