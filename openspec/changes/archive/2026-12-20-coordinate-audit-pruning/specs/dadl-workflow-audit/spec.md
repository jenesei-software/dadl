## ADDED Requirements

### Requirement: Coordinated multi-replica audit pruning

Runtime startup and periodic workflow-audit pruning SHALL acquire the storage
`workflow-audit-prune` maintenance lock inside the pruning transaction; when the lock
is not acquired the runtime MUST roll back and skip pruning without error, allowing
another replica to perform the sweep.

#### Scenario: Runtime skips pruning when another replica holds the lock

- **WHEN** a runtime runs startup/periodic audit pruning while the storage maintenance lock is held by another transaction
- **THEN** pruning is skipped cleanly and audit rows remain until a replica acquires the lock
