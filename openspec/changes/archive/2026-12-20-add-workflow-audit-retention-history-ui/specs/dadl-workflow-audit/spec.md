## ADDED Requirements

### Requirement: Workflow audit retention pruning

The storage port SHALL expose `prune_workflow_audit(older_than_days)` that removes
workflow audit entries older than the cutoff in transaction state/PostgreSQL and
returns the removed count. Runtime SHALL support `--audit-retention-days` /
`DADL_AUDIT_RETENTION_DAYS` and prune once at startup in a transaction when configured;
unset leaves audit rows untouched.

#### Scenario: Prune removes old entries without touching recent ones

- **WHEN** audit history exists and pruning runs with a 0-day cutoff versus a very large cutoff
- **THEN** the 0-day cutoff removes existing past entries (history total becomes 0) and the large cutoff removes none while recent entries remain readable

#### Scenario: Startup retention configuration prunes transactionally

- **WHEN** runtime starts with `audit_retention_days` configured on storage that supports pruning
- **THEN** old entries are pruned before serving and failures roll back/startup reports the error
