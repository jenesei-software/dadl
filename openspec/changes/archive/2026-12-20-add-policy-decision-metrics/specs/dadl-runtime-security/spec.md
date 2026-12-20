## ADDED Requirements

### Requirement: Policy decision metrics

`GET /metrics` SHALL include
`dadl_policy_decisions_total{entity,action,result}` counters tracking permission
authorization outcomes (`allowed`/`denied`) per entity/action when the active model
declares permissions, rendered deterministically alongside existing metrics.

#### Scenario: Policy decisions increment allowed and denied counters

- **WHEN** a permissions-enabled runtime handles an allowed entity request and a denied/missing-actor request and `/metrics` is scraped
- **THEN** labeled `allowed` and `denied` policy decision counters for the entity/action reflect those outcomes without breaking existing metrics
