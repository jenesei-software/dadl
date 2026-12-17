# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Stack** -> decision: `axum` 0.8 + `tokio` multi-thread runtime; binary `dadl-runtime` uses `clap` flags (`--model`, `--database-url`, `--app-id`, `--bind`, `--allow-destructive`).
- **Storage handle** -> decision: `Runtime` owns `Arc<tokio::sync::Mutex<Box<dyn StoragePort>>>`; mutations serialize under the mutex and wrap `begin_transaction`/commit/rollback; reads/queries use the same mutex without explicit transaction.
- **Schema revision** -> decision: compare active/target models by canonical JSON with `version` normalized to 0; identical skips apply; different/new sets target `version = active.version + 1` (initial keeps parsed version) and applies `SchemaPlanner::plan_with_backfills` with `RuntimeOptions { backfills, allow_destructive }`.
- **Computed evaluation** -> decision: per-entity TypeEnvironment/DependencyGraph built from model; stored record values become context variables; reference fields recursively resolve target records from storage with depth limit 8 and cycle guard; null/missing/cycle references become an Object with target fields set to Null so nested paths yield Null and `coalesce` works; computed values appear in response `"computed"` map (not in storage fields).
- **API shape** -> decision: record JSON `{id, version, extra, fields, computed}`; create/read/update/list/query/delete endpoints as specified; create body `{fields, extra?}`, patch body `{version, fields?, extra?}`, delete requires `?version=n`.
- **Query body** -> decision: `POST /api/entities/{entity}/query` JSON `{filters?: [{field,op,value}], sort?: [{field,direction}], limit?: u32, offset?: u32}` with AND-combined filters and ops `eq|ne|lt|lte|gt|gte|in|isnull`; default limit 50 offset 0.
- **JSON data mapping** -> decision: decimal serialized as string, request accepts string/number; UUID/date/datetime/string as strings; integers as numbers; booleans; null; extra opaque JSON (default `{}`). Unknown/computed fields rejected on write/query.
- **Error mapping** -> decision: JSON `{error:{code,message}}`; statuses NotFound 404, Unique/ForeignKey/ConcurrencyConflict/MigrationRequired 409, NotNull/Check 422, InvalidQuery/bad request/SchemaConflict 400, UnsupportedCapability 501, AdapterFailure/computed evaluation 500.
- **Issue Tracker slice** -> decision: add computed `display` (`concat(title," [",coalesce(status,"open"),"]")`) and `assignee_label` (`coalesce(assignee.name,"Unassigned")`) to issue entity in YAML/JSON; exercise full CRUD/query against in-memory and PostgreSQL.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Auth/permissions/CORS/TLS | Public deployment | Deferred follow-ups | architect |
| Computed field filter/sort/materialization | Query computed values | Deferred; API rejects computed predicates | architect |
| Connection pooling/concurrency | Production scaling | Deferred; single mutex-serialized storage handle | architect |
| UI Runtime/Studio/OpenAPI | Client generation | Deferred | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
