# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Metrics** -> decision: Metrics add `policy_decisions: Mutex<BTreeMap<(String,String,String),u64>>`; record_policy_decision(entity,action,result); render sorted `# HELP/# TYPE` + lines `dadl_policy_decisions_total{entity="...",action="...",result="..."} n` (only after at least one counter or always header? header always, lines for entries; tests look up label).
- **Instrumentation** -> decision: in `access::authorize` wrap inner logic; when runtime.model().permissions.is_some() record result allowed for Ok, denied for Err (including missing actor/role/condition compile). Action label action.as_name().
- **Tests/docs** -> decision: add security_api test with permissions seeded runtime allowed admin list + denied no-actor list then scrape metrics assert labels; docs/runtime metrics list + docs/roadmap R-05 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Per-row query policy filter counts | Details of row filtering | Counters reflect authorization decisions; row filtering remains in storage | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
