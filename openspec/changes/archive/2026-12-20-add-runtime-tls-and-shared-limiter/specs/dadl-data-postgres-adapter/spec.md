## ADDED Requirements

### Requirement: PostgreSQL shared rate-limit buckets

PostgreSQL adapter SHALL bootstrap `_dadl.rate_limits` keyed by `(app_id, bucket_key)`
and implement `take_rate_limit` with an atomic token-bucket upsert/update using
`clock_timestamp()` refill, clamping to capacity and consuming only when at least one
token is available.

#### Scenario: Postgres bucket shared across sessions

- **WHEN** independent PostgreSQL adapter sessions share app_id and call take_rate_limit with capacity/refill
- **THEN** tokens are shared atomically, extra concurrent/sequential calls deny without penalty, and refill allows later calls
