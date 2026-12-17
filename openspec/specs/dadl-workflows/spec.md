# dadl-workflows Specification

## Purpose

Define DADL state-machine workflows: authoring/validation rules, normalized model
representation, and runtime enforcement with role rules and transition actions.

## Requirements

### Requirement: Workflow declaration and state validation

A document MAY declare an optional root `workflows` mapping keyed by entity name. Each
workflow MUST declare `field` naming a non-computed enum field, `initial` naming a
declared enum value (matching the field default when present), and a non-empty
`transitions` sequence. Transitions MUST declare declared enum `from`/`to` values with
`from != to` and unique state pairs. Violations MUST report path-scoped
`DADL_INVALID_WORKFLOW` diagnostics.

#### Scenario: Valid workflow declaration

- **WHEN** an entity workflow names an enum field, valid initial state, and valid state transitions
- **THEN** analysis succeeds and the normalized model contains the workflow

#### Scenario: Invalid workflow states or fields

- **WHEN** a workflow references an unknown/non-enum/computed field, an unknown initial state, unknown transition states, duplicate pairs, or self-transitions
- **THEN** validation fails with path-scoped `DADL_INVALID_WORKFLOW` diagnostics

### Requirement: Workflow transition roles and set actions

Workflow transitions MAY declare `roles` as a non-empty unique string list (requiring
a `permissions` section for actor resolution) and MAY declare `set` mapping declared
non-computed non-reference fields other than the workflow field to type-valid literal
values (enum values must be declared). Unknown fields or invalid role/literal values
MUST report path-scoped `DADL_INVALID_WORKFLOW` diagnostics.

#### Scenario: Valid transition roles and set actions

- **WHEN** transitions declare role restrictions and literal assignments compatible with target field types
- **THEN** analysis accepts the workflow and preserves transition order, roles, and set values in the model

#### Scenario: Invalid role or action declarations

- **WHEN** roles are empty/duplicate/non-string, roles appear without permissions, or set targets unknown/computed/reference/workflow fields or wrong-typed literals
- **THEN** validation fails with path-scoped `DADL_INVALID_WORKFLOW` diagnostics

### Requirement: Runtime workflow enforcement

Runtime SHALL enforce workflows on writes: creating a workflow entity MUST set the
initial state when omitted/null and reject other supplied states with 422
`WORKFLOW_VIOLATION`; patching the workflow field MUST require a declared transition
for changed valid states (else 409 `INVALID_TRANSITION`), enforce transition roles,
and apply `set` assignments atomically. Unknown enum states remain 422
`CHECK_VIOLATION`. Failed writes MUST NOT mutate data.

#### Scenario: Workflow create initializes state

- **WHEN** a record is created without the workflow field or with the initial state
- **THEN** the stored record has the initial state; other supplied states return 422 `WORKFLOW_VIOLATION`

#### Scenario: Invalid transition rejected

- **WHEN** a patch changes the workflow field to a valid enum state with no declared transition from the current state
- **THEN** the API returns 409 `INVALID_TRANSITION` and the stored record is unchanged

#### Scenario: Transition roles and set actions apply

- **WHEN** an actor with an allowed transition role patches a declared transition that has `set` assignments
- **THEN** the transition succeeds atomically and assigned fields are applied to the stored record

#### Scenario: Unauthorized transition role rejected

- **WHEN** a declared transition requires roles and the actor role is not allowed
- **THEN** the API returns 403 `FORBIDDEN` without changing the record

#### Scenario: Models without workflows keep existing behavior

- **WHEN** runtime serves a model without a matching workflow for the entity
- **THEN** create and patch operations succeed without workflow checks
