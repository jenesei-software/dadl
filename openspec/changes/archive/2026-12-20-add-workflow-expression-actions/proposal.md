## Why

R-03: workflow `set` actions currently only accept literal values, so transitions
cannot derive values from the record or actor (for example set a resolution from the
title or timestamp-like string). Add expression-backed transition actions while keeping
literal assignments compatible.

## What Changes

- Extend `WorkflowTransitionModel` with `set_expressions: BTreeMap<String, String>`
  (serde default/skip empty so existing canonical JSON is unchanged for literals).
- Analyzer accepts `set.<field>: { expression: "<expr>" }` in addition to literals,
  compiling in the policy expression environment and requiring a result type compatible
  with the target field; invalid shapes/expressions/types report
  `DADL_INVALID_WORKFLOW`.
- Runtime applies literal assignments then evaluates `set_expressions` in field-name
  order against the proposed record/actor context (updating context between expressions),
  before guard evaluation; converts `ExprValue` to target `DataValue` (integer accepted
  for decimal), rejects mismatches/errors with 422 `WORKFLOW_VIOLATION`, and writes
  atomically.
- Update `dadl-devtools` inspect output, tests (analyzer + runtime), docs
  language/runtime/roadmap.

## Capabilities

- `dadl-workflows` (added): expression-valued workflow transition set actions.

## Assumptions

- Expression syntax/shape is a mapping with exactly one `expression` non-empty string;
  literal scalar values keep existing type validation.
- Expressions cannot assign reference fields or the workflow field (same target rules as
  literals).
- Evaluating sequential expressions sees literal values and earlier expression values by
  sorted target field name; guards see the final proposed record.
- `set_expressions` are serialized in canonical JSON when non-empty; existing literal-only
  models keep identical canonical output.
