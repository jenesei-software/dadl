## ADDED Requirements

### Requirement: Optional adapter pool statistics

`StoragePort` SHALL expose `pool_stats(&self) -> Option<PoolStats>` defaulting to
`None`; `PoolStats` carries `size`, `available`, `max_size`, and `waiting`.
PostgreSQL adapter MUST return pooled connection status; in-memory/custom adapters
remain compatible with the default.

#### Scenario: Pool stats exposed without breaking adapters

- **WHEN** capabilities/pool stats are queried on InMemoryStorage and PostgresStorage
- **THEN** memory returns None and PostgreSQL returns Some(deadpool status) while existing StoragePort implementations compile unchanged
