# dadl-permissions Specification

## Purpose

Define DADL declarative permissions: root configuration, normalized model,
validation diagnostics, and runtime role-based authorization on HTTP endpoints.

## Requirements

### Requirement: Permissions model and validation

A document MAY declare an optional root `permissions` mapping with required
`user_entity`, `role_field`, `role_name_field`, and `policies` keys. The analyzer MUST
validate references, a non-computed reference `role_field` targeting the role entity
with a string-like non-computed `role_name_field`, and policies mapping existing
entities and actions (`read`/`create`/`update`/`delete`) to non-empty unique role-name
lists. Violations MUST report path-scoped `DADL_INVALID_PERMISSIONS` diagnostics.

#### Scenario: Valid permissions declaration

- **WHEN** a model declares `permissions` with an existing user entity, reference role field, string role-name field, and valid entity action role lists
- **THEN** analysis succeeds and the normalized model contains the `permissions` configuration

#### Scenario: Invalid permissions configuration

- **WHEN** `permissions` references unknown entities/fields, uses a non-reference role field, a non-string role-name field, unknown action, or empty/duplicate role list
- **THEN** validation fails with path-scoped `DADL_INVALID_PERMISSIONS` diagnostics

### Requirement: Runtime actor authentication and authorization

When the active model declares `permissions`, runtime entity endpoints SHALL
authenticate the actor via a signed Bearer token subject when token auth is configured,
otherwise via `X-DADL-Actor` with a user-entity record UUID, resolve the actor role via
`role_field`/`role_name_field`, and allow an action only when the policy lists that
role or `*`. Missing/invalid actors MUST fail 401 `UNAUTHENTICATED`; missing policy or
role mismatch MUST fail 403 `FORBIDDEN`. `/health` and `/api/model` MUST remain open.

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
