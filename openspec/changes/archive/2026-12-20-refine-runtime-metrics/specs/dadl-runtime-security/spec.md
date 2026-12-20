## ADDED Requirements

### Requirement: Query, entity, and pool metrics

`GET /metrics` SHALL include `dadl_entity_operations_total{operation,result}` counters
for create/read/update/delete/list/query outcomes,
`dadl_storage_pool_connections{state="available|in_use|max"}`, and
`dadl_storage_pool_waiting_requests` gauges sourced from `StoragePort::pool_stats()`
(zeros when unavailable), without breaking existing metric names/formats.

#### Scenario: CRUD and pool metrics are reported

- **WHEN** record create/read/list/query operations run and `/metrics` is scraped
- **THEN** labeled operation counters reflect successful/error outcomes and pool gauge lines are present (memory adapter zeros, PostgreSQL adapter pool status)
