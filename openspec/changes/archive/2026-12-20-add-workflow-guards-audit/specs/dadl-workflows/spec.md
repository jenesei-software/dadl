## ADDED Requirements

### Requirement: Workflow transition guard expressions

A workflow transition MAY declare a non-empty `guard` expression string. The analyzer
MUST compile it in the policy expression environment (stored entity fields, reference
objects with `id` and target stored fields, `actor {id, role}`, `record_id`) and MUST
require a boolean result, reporting path-scoped `DADL_INVALID_WORKFLOW` diagnostics for
unknown properties, non-string/empty values, invalid expressions, or non-boolean
results.

#### Scenario: Valid guard declaration

- **WHEN** a transition declares a non-empty boolean guard expression over entity fields or actor
- **THEN** analysis accepts the workflow and preserves the guard in the normalized model

#### Scenario: Invalid guard declarations

- **WHEN** a guard is empty/non-string, references unknown fields/functions, or is not boolean
- **THEN** validation fails with path-scoped `DADL_INVALID_WORKFLOW` diagnostics at the transition guard path

### Requirement: Runtime workflow guard enforcement

On a state-changing transition with a `guard`, runtime MUST evaluate the guard against
the proposed record (current stored fields merged with the patch and transition `set`
values), resolved reference objects, `actor`, and `record_id` before applying the
update. A false, non-boolean, or erroring guard MUST return 422 `WORKFLOW_VIOLATION`
without mutating data; a true guard allows the transition and transition actions.

#### Scenario: Guard allows transition

- **WHEN** a patch triggers a declared transition whose guard evaluates true against the proposed record and actor
- **THEN** the transition and its `set` assignments succeed atomically

#### Scenario: Guard rejects transition

- **WHEN** a patch triggers a declared transition whose guard evaluates false or errors
- **THEN** the API returns 422 `WORKFLOW_VIOLATION` and the stored record remains unchanged

#### Scenario: Guards run after transition and role checks

- **WHEN** a patch requests an undeclared transition or uses a disallowed role on a guarded transition
- **THEN** runtime returns 409 `INVALID_TRANSITION` or 403 `FORBIDDEN` respectively without evaluating or mutating the record
