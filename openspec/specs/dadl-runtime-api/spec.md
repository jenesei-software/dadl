# dadl-runtime-api Specification

## Purpose

Define the DADL Runtime HTTP API: schema bootstrap/synchronization, computed-field
evaluation on reads, CRUD/list/query endpoints, JSON mapping, transactional mutations,
and structured error responses.

## Requirements

### Requirement: Model bootstrap and schema synchronization

Runtime startup SHALL load/analyze the DADL model and reconcile it with active stored
`ApplicationModel`: identical content ignoring revision version MUST skip migration;
changed/new content MUST bump revision (`active.version + 1`, or model version for
initial), plan with `SchemaPlanner::plan_with_backfills`, and apply via `StoragePort`
with configured backfill/destructive options. Invalid model diagnostics or migration
failures MUST abort startup with an error.

#### Scenario: Initial model applies schema

- **WHEN** runtime starts for an app with no active schema
- **THEN** the initial plan is applied, target model becomes active, and the runtime is ready

#### Scenario: Identical restart skips migration

- **WHEN** runtime starts again with the same model content
- **THEN** no new schema migration is applied and the existing active model is reused

#### Scenario: Invalid model or migration failure aborts startup

- **WHEN** the model fails analysis or schema application fails
- **THEN** runtime returns a startup error without serving requests

### Requirement: Computed-field evaluation on reads

Runtime SHALL evaluate declared computed fields for record read/query responses using
`dadl-expressions` and `dadl-dependencies` per entity, supporting computed dependency
chains and nested reference paths resolved from storage (depth/cycle guarded with a
null-object fallback for null/missing references). Computed values MUST appear in the
response `computed` object; writes and queries referencing computed fields MUST be
rejected.

#### Scenario: Computed chains and nested references evaluate

- **WHEN** a record is read/listed/queried and its entity has computed fields including chains and `assignee.name` style references
- **THEN** response `computed` contains evaluated values matching the dependency expressions

#### Scenario: Null references evaluate safely

- **WHEN** a reference field is null or its target record is missing and an expression uses `coalesce(assignee.name, ...)`
- **THEN** evaluation succeeds with the fallback value instead of failing path resolution

#### Scenario: Computed writes and predicates are rejected

- **WHEN** a client supplies a computed field in a write body or filters/sorts by a computed field
- **THEN** the API returns a client error (`SCHEMA_CONFLICT` or `INVALID_QUERY`) without mutating data

### Requirement: HTTP CRUD and list endpoints

API SHALL expose `/health`, `/api/model`, list `GET /api/entities/{entity}?limit=&offset=`,
create `POST /api/entities/{entity}`, read `GET /api/entities/{entity}/{id}`, update
`PATCH /api/entities/{entity}/{id}`, delete `DELETE /api/entities/{entity}/{id}?version=n`.
Mutations MUST run in StoragePort transactions; responses use
`{id,version,extra,fields,computed}`; statuses are 201/200/204 and 404 for missing.

#### Scenario: CRUD lifecycle with transactions

- **WHEN** a client creates, reads, patches, lists, and deletes an entity record through the API
- **THEN** each operation succeeds with documented status/body and mutations commit atomically

#### Scenario: Concurrency and validation errors

- **WHEN** a patch uses a stale version or a write violates model constraints
- **THEN** the API returns a structured 409/422 error and data remains unchanged

### Requirement: Typed query endpoint

`POST /api/entities/{entity}/query` SHALL accept JSON with optional `filters` (ANDed
typed `eq/ne/lt/lte/gt/gte/in/isnull`), `sort`, `limit`, `offset` and return
`{items, total, limit, offset}` with computed fields on items. Invalid fields,
operators, literal types, or pagination MUST return 400 `INVALID_QUERY`.

#### Scenario: Filtered sorted page returns computed items

- **WHEN** a client posts filters, sort, and pagination for stored fields
- **THEN** items are returned deterministically with total/page metadata and evaluated computed fields

#### Scenario: Invalid query is rejected

- **WHEN** a query references an unknown/computed field, bad operator, invalid literal, or bad pagination
- **THEN** the API returns 400 `INVALID_QUERY`

### Requirement: JSON data and error mapping

API SHALL map stored types to JSON (decimal string preserving precision; UUID/date/
datetime/string strings; integers; booleans; null) and request JSON to DataValue
(decimal string/number). Errors MUST return `{error:{code,message}}` with statuses:
NotFound 404; Unique/ForeignKey/ConcurrencyConflict/MigrationRequired 409;
NotNull/Check 422; InvalidQuery/SchemaConflict/bad request 400; UnsupportedCapability
501; AdapterFailure 500.

#### Scenario: JSON type mapping round-trips

- **WHEN** a record with decimal/date/datetime/reference/extra values is created and read
- **THEN** JSON response preserves decimal string precision and typed string formats

#### Scenario: Error response shape and status mapping

- **WHEN** API operations fail with storage or validation errors
- **THEN** responses use the structured error object and mapped HTTP status code

### Requirement: Authorization error responses

When a model declares `permissions`, authorization failures on entity endpoints MUST
return structured `{error:{code,message}}` JSON with status 401 and code
`UNAUTHENTICATED` for missing/invalid/unknown actors, or status 403 and code
`FORBIDDEN` for denied actions. Denied requests MUST NOT mutate stored data.

#### Scenario: Authentication error shape

- **WHEN** an entity endpoint is called on a permissions-enabled model without a valid actor header
- **THEN** the response is 401 JSON with code `UNAUTHENTICATED` and data is unchanged

#### Scenario: Authorization error shape

- **WHEN** an authenticated actor lacks the policy role for the requested action
- **THEN** the response is 403 JSON with code `FORBIDDEN` and data is unchanged

### Requirement: Static web runtime hosting

`dadl-runtime` SHALL accept optional `--web-dir <dir>` and serve built web assets while
`/health`, `/api/model`, and entity API routes keep precedence. Unknown non-API paths
MUST serve `<web-dir>/404.html` with `404 Not Found` when present; otherwise they fall
back to `index.html` (SPA). Startup MUST fail if the directory does not exist; library
callers MUST configure the same hosting on a runtime router.

#### Scenario: Static assets and SPA fallback are served

- **WHEN** `--web-dir` points to a built app containing `index.html` and assets without `404.html`
- **THEN** root/assets requests return those files and unknown non-API paths return `index.html`

#### Scenario: Static not-found page is served with 404

- **WHEN** `--web-dir` contains `404.html` and a client requests an unknown non-API path
- **THEN** the response has status 404 and returns the `404.html` content

#### Scenario: API routes keep precedence

- **WHEN** static hosting is enabled and a client requests `/api/model` or `/health`
- **THEN** the API handler responds instead of static fallback

#### Scenario: Missing web directory fails startup

- **WHEN** `--web-dir` points to a nonexistent path
- **THEN** runtime startup returns an error before serving requests

### Requirement: Concurrent request storage sessions

The runtime SHALL acquire storage through a lease: when the adapter's `open_session`
returns a session, request storage work MUST use that independent session without
holding the global storage mutex for the request duration; otherwise it MUST fall back
to the exclusive locked base storage. CRUD/query/transaction semantics and schema-state
reads MUST remain unchanged.

#### Scenario: Concurrent requests run without global mutex serialization

- **WHEN** two requests are handled by a runtime whose adapter provides `open_session`
- **THEN** both leases are acquired independently and each request uses its own session/transaction

#### Scenario: Non-session adapter keeps exclusive transaction safety

- **WHEN** a runtime uses an adapter whose `open_session` returns `None` (for example InMemoryStorage)
- **THEN** requests use the existing locked base storage and all transaction/rollback tests remain valid

### Requirement: Runtime HTTP observability metrics

The runtime SHALL expose `GET /metrics` returning Prometheus text
(`text/plain; version=0.0.4`) with per-process counters for total HTTP requests,
responses with status >=400, total request duration seconds/count, rate-limited
requests, and build info. Metrics MUST update for handled/rate-limited requests and
`/metrics` MUST remain available without rate limiting and take precedence over static
web fallback.

#### Scenario: Metrics endpoint reports request counters

- **WHEN** requests are sent to `/health` and an unknown path and then `GET /metrics` runs
- **THEN** response is Prometheus text with `dadl_http_requests_total`, `dadl_http_errors_total`, duration sum/count, and build info values reflecting prior requests

#### Scenario: Rate-limited requests are counted and metrics remains scrapeable

- **WHEN** a rate-limited runtime rejects a request with 429 and `GET /metrics` is requested
- **THEN** `dadl_rate_limited_requests_total` increments and `/metrics` still returns 200 despite exhausted rate-limit tokens

### Requirement: Per-client IP rate limiting mode

The runtime SHALL support `SecurityOptions.rate_limit_per_ip` (`--rate-limit-per-ip`)
using `--rate-limit-rps` as each client bucket rate. When enabled it MUST key buckets by
first `X-Forwarded-For` hop, else `X-Real-IP`, else peer `ConnectInfo` address, else
`global`, maintain bounded/pruned buckets, and reject only clients over their own limit;
when disabled it MUST keep the existing single global bucket.

#### Scenario: Per-IP buckets isolate clients

- **WHEN** per-IP mode is enabled with rate 1 and requests alternate between two client IP headers
- **THEN** each client gets an independent bucket (second request from same IP is 429 while another IP still gets 200) and rate-limited metrics count rejects

#### Scenario: Global mode remains compatible

- **WHEN** per-IP mode is disabled/unset
- **THEN** existing global token-bucket behavior and structured 429 responses remain unchanged

### Requirement: Optional dev endpoint bearer authentication

When `/api/dev/*` endpoints are enabled and `SecurityOptions.dev_token` /
`--dev-token` / `DADL_DEV_TOKEN` is configured, the runtime SHALL require
`Authorization: Bearer <token>` on `/api/dev/*` (constant-time compare) and return
`401 UNAUTHENTICATED` otherwise. Empty dev token MUST fail config validation. With no
dev token configured, dev endpoints keep local unauthenticated behavior; disabled dev
endpoints still return 404.

#### Scenario: Dev endpoints require matching bearer token

- **WHEN** `dev_endpoints` and `dev_token` are enabled and `/api/dev/check` or
  `/api/dev/templates` is called without/wrong bearer versus correct bearer
- **THEN** missing/wrong token returns 401 `UNAUTHENTICATED` and correct token returns normal 200 dev response

#### Scenario: Empty token rejected and no-token local mode preserved

- **WHEN** runtime is configured with an empty dev token, or dev endpoints with no token
- **THEN** empty token fails startup configuration; no-token dev endpoints remain accessible locally

### Requirement: Runtime plugin capability gating

Runtime startup SHALL validate that the model enables plugins providing its required
capabilities: model-section plugins, `@dadl/plugin-runtime-http` for feature-bearing
models, `@dadl/plugin-web-runtime` for views, and the plugin matching
`StoragePort::provider_ids()` when advertised. Missing plugins MUST fail startup with
a configuration error naming the plugin; bare envelope models remain accepted.

#### Scenario: Missing runtime/storage plugin rejected

- **WHEN** runtime starts with a model enabling only `@dadl/plugin-data-core` (entities) and an in-memory adapter
- **THEN** startup fails with a configuration error naming missing `@dadl/plugin-runtime-http`/storage plugin, while `@dadl/preset-app` starts successfully

### Requirement: Runtime model hot reload

`Runtime` SHALL expose `reload_model(model)` that skips identical canonical content,
otherwise bumps target version (`active.version + 1`), plans/applies schema changes
using stored backfill/destructive options, rebuilds computed runtimes, and atomically
swaps active runtime model/computed state. Errors MUST leave previous state serving.

#### Scenario: Reload updates model and computed behavior

- **WHEN** a running runtime reloads a changed model (new computed expression or schema-compatible changes)
- **THEN** `/api/model` reports the new version/model and subsequent reads evaluate updated computed fields without restart, while failures keep prior model/version

### Requirement: Model file watcher

When `model_watch_path` and a non-zero interval are configured (CLI `--watch-model`,
`--watch-model-interval-seconds`, env vars; `dadl dev --watch`), runtime SHALL poll the
model file, ignore unchanged or invalid content, and reload valid changed content
using `reload_model`. The background task MUST stop when runtime state is dropped.

#### Scenario: Editing model file hot reloads runtime

- **WHEN** a runtime starts with a watched model file, then the file is rewritten with a valid changed model
- **THEN** within the poll interval `/api/model` and record computed values reflect the new model without restarting the process
