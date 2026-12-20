## ADDED Requirements

### Requirement: PostgreSQL transaction advisory maintenance locks

PostgreSQL adapter SHALL implement `try_acquire_maintenance_lock` in the active
transaction using `pg_try_advisory_xact_lock(hashtext(app_id), hashtext(lock_name))`,
returning false when held elsewhere without blocking and releasing on commit or
rollback.

#### Scenario: Postgres maintenance lock exclusivity

- **WHEN** one PostgreSQL session acquires an app maintenance lock in a transaction, a second session requests the same lock, and the first rolls back
- **THEN** the second receives false while the first is active and true after the first transaction ends
