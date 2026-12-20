## ADDED Requirements

### Requirement: Optional maintenance lock operation

`StoragePort` SHALL expose `try_acquire_maintenance_lock(lock_name) -> Result<bool>`
defaulting to `Ok(true)` for adapters without shared coordination. Shared adapters
MUST return false when another live transaction holds the named lock and true when
acquired; locks MUST be scoped to the adapter transaction/app.

#### Scenario: Maintenance lock default and shared behavior

- **WHEN** a custom or in-memory adapter is asked for a maintenance lock or two PostgreSQL transactions request the same app/lock
- **THEN** default adapters return true and PostgreSQL grants the first transaction and denies the concurrent second until release
