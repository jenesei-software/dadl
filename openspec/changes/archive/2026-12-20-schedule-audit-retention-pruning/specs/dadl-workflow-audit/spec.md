## ADDED Requirements

### Requirement: Periodic workflow audit retention

When `audit_retention_days` is configured and `audit_retention_interval_seconds` is
non-zero, runtime SHALL spawn a background task that periodically runs transactional
`StoragePort::prune_workflow_audit(days)` on the active storage, stops when runtime
state is dropped, and continues after errors. Startup pruning remains immediate.

#### Scenario: Periodic prune removes newly aged audit entries

- **WHEN** runtime starts with retention days=0 and a 1-second interval, a record transitions after startup creating an audit entry, and the interval elapses
- **THEN** the periodic task deletes that audit entry so record history total returns to 0 without another restart
