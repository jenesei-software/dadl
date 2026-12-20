## Why

R-05 optional refinements: `/metrics` reports HTTP/rate/build metrics but no
query/entity operation or storage pool counters.

## What Changes

- Add `PoolStats` + `StoragePort::pool_stats()` default `None`; PostgreSQL returns
  deadpool `pool.status()` (size/available/max/waiting).
- Extend `Metrics` with labeled entity operation counters
  (`dadl_entity_operations_total{operation,result}`) for create/read/update/delete/
  list/query and storage pool gauges (`dadl_storage_pool_connections{state}` and
  `dadl_storage_pool_waiting_requests`), always rendered (zeros when no pool).
- Instrument runtime CRUD/list/query handlers to record success/failure; metrics
  handler asynchronously reads pool stats from a storage lease.
- Add metrics test assertions and docs/roadmap update.

## Capabilities

- `dadl-runtime-security` (modified): Prometheus metrics endpoint refined.
- `dadl-data-port-api` (modified): optional adapter pool stats descriptor.

## Assumptions

- Entity operation counters count storage-operation outcomes (success/error) rather
  than every HTTP validation/auth failure; auth/permission HTTP statuses remain in
  HTTP counters.
- Pool gauges are zero when adapter returns no pool stats; `in_use = size - available`.
