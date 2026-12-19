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
