# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Model** -> decision: add `#[serde(default, skip_serializing_if = "BTreeMap::is_empty")] pub set_expressions: BTreeMap<String, String>` to `WorkflowTransitionModel`; analyzer constructs empty map for literal-only transitions; inspect merges expression entries into set map as `= <expr>`.
- **Analyzer** -> decision: in workflow set loop, if value is mapping: only key `expression`; string non-empty; reject unknown property/non-string/empty at child path; compile with `policy_environment_from_entities(entities, entity_name)`; expected ValueType: string/email/text/enum->String, integer->Integer, decimal->Decimal or Integer, boolean->Boolean, date->Date, datetime->DateTime; mismatch/compile error -> DADL_INVALID_WORKFLOW at target path; insert `set_expressions`. Scalar keeps existing literal validation. Target field restrictions unchanged (non-computed, non-reference, not workflow).
- **Runtime** -> decision: in `apply_update_workflow`, after literal set loop build `proposed_record = current.clone()` with patch.fields; iterate `transition.set_expressions` sorted BTreeMap: compile with `policy_type_environment(model, entity)` (or error workflow_violation), build context via `build_policy_context(storage, model, entity, &proposed_record, actor, current.id)` for each expression, evaluate, convert via `expr_value_to_data_value(value, field_type)` (String/Enum, Integer, Decimal from Integer/Decimal, Boolean, Date, DateTime; Null -> Null; mismatch error), insert into patch.fields and proposed_record.fields; then guard uses same proposed_record/context (rebuild context after expressions); errors -> ApiError::workflow_violation.
- **Tests/docs** -> decision: analyzer tests valid expression normalized + invalid mapping/type/unknown; runtime_api new test workflow expression action with guard referencing computed field, ensure stored value and rollback on evaluation error? Add at least success + type mismatch/guard? Runtime test create ticket with title, transition open->done with `resolution: {expression: 'concat(title, "!")'}` and guard `resolution == "Fix!"`; PATCH status done responses resolution "Fix!"; also invalid expression runtime hard to construct since analyzer rejects; can use model from analyzer valid but field enum invalid? skip error runtime test via maybe fake? Add success test; analyzer covers invalid. Update docs/language workflows, docs/runtime transition actions, docs/roadmap R-03 note.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Audit retention/export/history UI | Remaining R-03 scope | Separate follow-up | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
