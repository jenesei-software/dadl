## Why

R-05 optional refinement: `/metrics` reports HTTP/entity/pool metrics but no
policy-decision counters; operators cannot observe allowed/denied permission checks
per entity/action.

## What Changes

- Add `dadl_policy_decisions_total{entity,action,result="allowed|denied"}` counter to
  runtime metrics, incremented when `authorize` evaluates permissions for an entity
  action (allowed success or any authorization error).
- Extend metrics tests to cover allowed/denied policy decisions; update docs/roadmap
  R-05 fully complete.

## Capabilities

- `dadl-runtime-security` (modified): per-rule policy decision metrics.

## Assumptions

- Policy counters count runtime authorization decisions (not per-row storage
  pushdown filters) and are in-process like other runtime metrics.
