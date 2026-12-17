# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Async trait shape** -> decision: use `async_trait` on a logical `StoragePort` trait with a single active transaction managed by the adapter (`begin_transaction`/`commit_transaction`/`rollback_transaction`); runtime-neutral, tested with `pollster`. Concrete runtime/driver remains for the PostgreSQL adapter.
- **Mutation outside transaction** -> decision: reject with `AdapterFailure`; reads/queries use the active transaction snapshot when present, otherwise committed state.
- **Schema application and transactions** -> decision: `apply_schema_plan` fails with `SchemaConflict` while a record transaction is open.
- **Schema plan DTO** -> decision: `SchemaPlan` carries `from_version`, `to_version`, ordered `SchemaChange` entries, `target_model`, and deterministic SHA-256 `plan_hash`; planner diff engine remains follow-up.
- **Schema change classes in memory adapter** -> decision: memory adapter supports `Additive` and `Destructive` (only with explicit `allow_destructive`); `Backfill` returns `UnsupportedCapability`.
- **Decimal and extra values** -> decision: `DataValue::Decimal` stores a canonical decimal string; `extra` is opaque `serde_json::Value` with no typed query support.
- **Dependencies** -> decision: `dadl-data` uses only `async-trait`, `dadl-model`, `serde_json`, `sha2`, and `uuid`; no SQL/driver/provider dependency.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Schema planner diff and backfill transformations | Automatic planning of model changes | Deferred to follow-up schema-planner/PostgreSQL adapter change | architect |
| PostgreSQL adapter, driver/runtime choice, DDL/SQL execution | Real persistence | Deferred to `implement-postgres-data-adapter` | architect |
| Explicit rename-stable identifiers | Rename preservation | Deferred to `add-rename-stable-identifiers` language change | architect |
| Computed fields evaluation and materialization | Expression Engine integration | Deferred; memory adapter has no computed fields or implicit materialization | architect |
| Permissions and row-level filtering | Query authorization | Deferred to Permissions change | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
