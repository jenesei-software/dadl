# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Driver/runtime and TLS** -> decision: `tokio-postgres` + `tokio` with `NoTls` for this local slice; pooling/reconnect/TLS are follow-ups.
- **Connection and app binding** -> decision: `PostgresStorage::connect(database_url, app_id)` opens one client connection, binds the adapter to one application, and bootstraps `_dadl` idempotently.
- **Application schema naming** -> decision: platform generates a safe unique schema name from `app_id` (`dadl_` + sanitized id, length-safe with hash suffix when needed), stores it in `_dadl.applications`, and uses the stored name.
- **Transaction implementation** -> decision: adapter tracks an active transaction flag and executes `BEGIN`/`COMMIT`/`ROLLBACK` on the client; mutations require an active transaction; schema apply is rejected with `SchemaConflict` while a record transaction is open.
- **SQL parameter encoding** -> decision: values are bound as text parameters and cast in SQL expressions (`$n::text::<pg_type>`), keeping typed logical values and avoiding driver-specific date/decimal features; reads cast columns to text and convert back to `DataValue`.
- **Model persistence** -> decision: `_dadl.model_versions.model_json` stores canonical model JSON; `dadl-model` derives `Deserialize` so `schema_state` can load active models, with `DefaultValue` string deserialization normalized by `field_type` when used as a default.
- **Test database** -> decision: conformance tests use `DADL_TEST_DATABASE_URL` (local Docker PostgreSQL `localhost:55432`, database `dadl_test`, user/password `postgres`); tests skip integration assertions when the variable is unset.
- **Unsupported schema classes** -> decision: PostgreSQL adapter supports `Additive` and `Destructive` (with explicit opt-in) and rejects `Backfill` with `UnsupportedCapability`, matching capability descriptor; planner diff/backfill execution remains follow-up.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Connection pooling/reconnect/TLS | Production reliability | Deferred follow-up | architect |
| Schema planner diff engine and backfill transformations | Automatic migrations | Deferred to schema-planner follow-up; plans applied as supplied | architect |
| Explicit rename-stable identifiers | Rename preservation | Deferred language change | architect |
| Computed field evaluation/materialization | Expression integration | Deferred Expression/Dependency changes | architect |
| Permissions/row-level filtering | Query authorization | Deferred Permissions change | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
