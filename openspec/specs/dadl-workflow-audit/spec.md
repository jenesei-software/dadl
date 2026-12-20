# dadl-workflow-audit Specification

## Purpose
Define durable workflow transition audit history in the Data Engine adapters and the
runtime history endpoint, including atomic recording, ordering, paging, and access
control.

## Requirements

### Requirement: Durable workflow transition audit

Successful state-changing workflow transitions MUST append an audit entry containing
entity, record id, from state, to state, optional actor id/role, and occurrence
timestamp in the same storage transaction as the record update. In-memory storage MUST
keep entries in transaction state and roll them back with failed transactions;
PostgreSQL MUST persist them in `_dadl.workflow_audit`. Non-transition patches, failed
transitions, and rolled-back transactions MUST NOT create entries.

#### Scenario: Successful transition records audit atomically

- **WHEN** an authorized patch changes a workflow state through a declared transition and commits
- **THEN** exactly one audit entry is persisted with the transition states and actor metadata

#### Scenario: Failed or rolled-back transition leaves no audit

- **WHEN** a transition fails guard/validation/update or its transaction rolls back
- **THEN** no workflow audit entry remains for that attempt

### Requirement: Workflow history storage query

The storage port MUST expose paged workflow history per entity and record id ordered
oldest-to-newest by monotonic entry id, returning entries with entity, record id,
transition states, optional actor id/role, occurrence timestamp, total, limit, and
offset. Unknown entities or missing records MUST return `NotFound`.

#### Scenario: History query returns ordered paged entries

- **WHEN** a record undergoes multiple workflow transitions and storage history is requested with limit/offset
- **THEN** entries are returned chronologically with accurate total and paging metadata

### Requirement: Workflow history HTTP endpoint

The runtime MUST expose `GET /api/entities/{entity}/{id}/history?limit=&offset=`
returning `{items,total,limit,offset}` where each item has `id`, `entity`,
`record_id`, `from`, `to`, `actor_id`, `actor_role`, and `occurred_at`. Unknown
entities or missing records MUST return 404; read authorization and record `where`
policy MUST apply when permissions are enabled.

#### Scenario: History endpoint enforces access and not-found rules

- **WHEN** a client without read permission or violating record `where` requests history, or requests an unknown entity/record
- **THEN** runtime returns 403 `FORBIDDEN` or 404 `NOT_FOUND` respectively without exposing entries

### Requirement: Workflow audit CSV export

`GET /api/entities/{entity}/{id}/history` SHALL support `format=csv` (default `json`)
returning `text/csv; charset=utf-8` with columns
`id,entity,record_id,from,to,actor_id,actor_role,occurred_at`, RFC-4180 escaping, and
the same permission/policy/pagination/order semantics as JSON history. Unknown formats
MUST return 400; JSON default output MUST remain unchanged.

#### Scenario: History exports CSV rows

- **WHEN** an authorized actor requests record history with `?format=csv`
- **THEN** response is CSV attachment with header and transition rows matching JSON history pagination/order, including actor id/role and occurred_at

#### Scenario: Invalid format rejected and permissions enforced

- **WHEN** `format=xml` is requested, or an unauthorized/unknown record is requested
- **THEN** response returns 400 INVALID_QUERY or existing 401/403/404 behavior without data leak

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

### Requirement: Periodic workflow audit retention

When `audit_retention_days` is configured and `audit_retention_interval_seconds` is
non-zero, runtime SHALL spawn a background task that periodically runs transactional
`StoragePort::prune_workflow_audit(days)` on the active storage, stops when runtime
state is dropped, and continues after errors. Startup pruning remains immediate.

#### Scenario: Periodic prune removes newly aged audit entries

- **WHEN** runtime starts with retention days=0 and a 1-second interval, a record transitions after startup creating an audit entry, and the interval elapses
- **THEN** the periodic task deletes that audit entry so record history total returns to 0 without another restart

### Requirement: Coordinated multi-replica audit pruning

Runtime startup and periodic workflow-audit pruning SHALL acquire the storage
`workflow-audit-prune` maintenance lock inside the pruning transaction; when the lock
is not acquired the runtime MUST roll back and skip pruning without error, allowing
another replica to perform the sweep.

#### Scenario: Runtime skips pruning when another replica holds the lock

- **WHEN** a runtime runs startup/periodic audit pruning while the storage maintenance lock is held by another transaction
- **THEN** pruning is skipped cleanly and audit rows remain until a replica acquires the lock
