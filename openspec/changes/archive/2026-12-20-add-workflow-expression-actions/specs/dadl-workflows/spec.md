## ADDED Requirements

### Requirement: Workflow expression set actions

Workflow transition `set` MAY use `{expression: "<expr>"}` for declared non-computed
non-reference fields other than the workflow field. Analyzer MUST compile expressions
in the policy environment with target-compatible result type or emit
`DADL_INVALID_WORKFLOW`. Runtime MUST evaluate them after literal assignments in
field-name order before guard checks against the proposed record/actor, store typed
values atomically, and return 422 `WORKFLOW_VIOLATION` on evaluation errors.

#### Scenario: Expression action accepted and applied before guard

- **WHEN** a transition assigns `{expression: "concat(title, \"!\")"}` to a string field and a guard references that field
- **THEN** analysis accepts and preserves the expression and runtime stores the computed value before evaluating the guard

#### Scenario: Invalid expression action rejected

- **WHEN** a set entry has malformed expression mapping, unknown field/function, or wrong result type
- **THEN** analyzer reports `DADL_INVALID_WORKFLOW` at the set target path; runtime expression errors return 422 `WORKFLOW_VIOLATION` without mutation
