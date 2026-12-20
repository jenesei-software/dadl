---
navTitle: "Runtime API"
---

# DADL Runtime API

`dadl-runtime` is the HTTP runtime over the DADL Data Engine. It loads and analyzes a
DADL model, synchronizes its schema to a `StoragePort`, exposes CRUD/list/query
endpoints, and attaches evaluated computed fields to record responses.

## Crates and wiring

- Library crate `dadl-runtime` (`Runtime`, `RuntimeOptions`, `RuntimeError`, `router`)
  works with any `StoragePort` (in-memory for tests, PostgreSQL for real runs).
- Binary `dadl-runtime` connects to PostgreSQL through `dadl-data-postgres` using a
  pooled connection manager with configurable reconnect/retry and TLS options
  (`PostgresOptions`) and serves the axum router.
- `Runtime` owns the base `StoragePort` behind a mutex used to open per-request
  sessions when the adapter supports `open_session()` (PostgreSQL clones its pool/app
  metadata into an independent session with its own transaction), so HTTP requests run
  concurrently within pool limits; adapters without sessions (`InMemoryStorage`) fall
  back to the exclusive locked base storage. Mutating endpoints run inside
  `begin_transaction`/`commit_transaction` (rollback on error). The PostgreSQL adapter
  pools connections and reconnects after dropped connections per session.
- Per-entity computed expressions are compiled with `dadl-expressions` and ordered
  with a `dadl-dependencies` `DependencyGraph` at startup.

## Binary usage

```bash
cargo run -p dadl-runtime -- \
  --model examples/issue-tracker/dadl.yaml \
  --database-url postgres://postgres:postgres@localhost:55432/dadl_test \
  --bind 127.0.0.1:3000
```

Flags:

| Flag | Meaning |
|---|---|
| `--model <path>` | Required `.yaml`, `.yml`, or `.json` DADL model |
| `--database-url <url>` | Required PostgreSQL connection URL |
| `--app-id <id>` | Storage app id; defaults to `model.application.id` and must match it |
| `--bind <addr>` | HTTP bind address, default `127.0.0.1:3000` |
| `--allow-destructive` | Opt in to destructive schema changes at startup |
| `--web-dir <dir>` | Serve built web assets (404 page when present, else SPA fallback) |
| `--token-secret <secret>` | Enable signed bearer-token auth (env `DADL_AUTH_SECRET`) |
| `--dev-endpoints` | Enable local `/api/dev/*` endpoints (disabled by default) |
| `--dev-token <token>` | Require bearer token on `/api/dev/*` (env `DADL_DEV_TOKEN`) |
| `--cors-origin <origin>` | Allowed CORS origin (repeatable; env `DADL_CORS_ORIGINS` comma list) |
| `--rate-limit-rps <n>` | Rate limit in requests/second (`0`/unset disables) |
| `--rate-limit-per-ip` | Use independent token buckets per client IP instead of one global bucket |
| `--rate-limit-shared` | Use PostgreSQL-backed shared token buckets across runtime instances (env `DADL_RATE_LIMIT_SHARED`; requires `--rate-limit-rps` and PostgreSQL) |
| `--tls-cert <pem>` | Optional PEM certificate chain enabling HTTPS termination (env `DADL_TLS_CERT`; requires `--tls-key`) |
| `--tls-key <pem>` | Optional PEM PKCS#8 private key for `--tls-cert` (env `DADL_TLS_KEY`) |
| `--audit-retention-days <n>` | Delete workflow audit rows older than `n` days on startup and periodically (env `DADL_AUDIT_RETENTION_DAYS`; unset disables) |
| `--audit-retention-interval-seconds <n>` | Periodic audit pruning interval in seconds, default `3600`; `0` disables periodic runs (env `DADL_AUDIT_RETENTION_INTERVAL_SECONDS`) |
| `--token-ttl-seconds <n>` | Access token lifetime returned by refresh (default `3600`; env `DADL_TOKEN_TTL_SECONDS`) |
| `--refresh-ttl-seconds <n>` | Refresh token lifetime (default `86400`; env `DADL_REFRESH_TTL_SECONDS`) |
| `--revoked-token <value>` | Static revoked bearer token or `jti` (repeatable; env `DADL_AUTH_REVOKED_TOKENS` comma list) |
| `--oidc-jwks-file <path>` | Local JWKS JSON file enabling OIDC RS256 bearer verification (env `DADL_OIDC_JWKS_FILE`) |
| `--oidc-jwks-url <url>` | Remote JWKS URL fetched over HTTP(S) (env `DADL_OIDC_JWKS_URL`) |
| `--oidc-discovery-url <url>` | OIDC discovery document URL resolving `jwks_uri` and validating `issuer` (env `DADL_OIDC_DISCOVERY_URL`) |
| `--oidc-jwks-cache-seconds <n>` | Remote JWKS cache TTL in seconds, default `300`; `0` disables caching (env `DADL_OIDC_JWKS_CACHE_SECONDS`) |
| `--oidc-issuer <iss>` | Expected OIDC `iss` claim (env `DADL_OIDC_ISSUER`) |
| `--oidc-audience <aud>` | Expected OIDC `aud` claim (env `DADL_OIDC_AUDIENCE`) |
| `--oidc-client-id <id>` | Public OIDC client id enabling hosted authorization-code login (env `DADL_OIDC_CLIENT_ID`) |
| `--oidc-client-secret <secret>` | Optional confidential client secret used only server-side for code exchange (env `DADL_OIDC_CLIENT_SECRET`) |
| `--oidc-redirect-uri <uri>` | Registered OIDC redirect URI returning to the web runtime callback (env `DADL_OIDC_REDIRECT_URI`) |
| `--oidc-scopes <scopes>` | Space-separated OIDC scopes (default `openid profile email`; env `DADL_OIDC_SCOPES`) |
| `--oidc-authorization-endpoint <url>` | Explicit OIDC authorization endpoint (otherwise from discovery; env `DADL_OIDC_AUTHORIZATION_ENDPOINT`) |
| `--oidc-token-endpoint <url>` | Explicit OIDC token endpoint (otherwise from discovery; env `DADL_OIDC_TOKEN_ENDPOINT`) |
| `--database-pool-size <n>` | PostgreSQL pool size, default `8` (`1..=64`; env `DADL_DATABASE_POOL_SIZE`) |
| `--database-connect-timeout-seconds <n>` | Connect/create/checkout timeout in seconds, default `10` (`1..=300`; env `DADL_DATABASE_CONNECT_TIMEOUT_SECONDS`) |
| `--database-connect-retries <n>` | Startup connect retries, default `3` (`0..=20`; env `DADL_DATABASE_CONNECT_RETRIES`) |
| `--database-tls-mode <mode>` | `disable` (default), `require`, or `verify-full` (env `DADL_DATABASE_TLS_MODE`) |
| `--database-ca-cert <path>` | Optional PEM CA certificate for `verify-full` only (env `DADL_DATABASE_CA_CERT`) |
| `--watch-model` | Watch the `--model` file and hot-reload schema/computed state on valid changes (env `DADL_WATCH_MODEL`) |
| `--watch-model-interval-seconds <n>` | Model watcher polling interval in seconds, default `1` (env `DADL_WATCH_MODEL_INTERVAL_SECONDS`) |

The runtime binary itself applies migrations at startup; use
`dadl migrate <model>` (see `docs/devtools.md`) to preview/apply plans with
`--dry-run`, `--allow-destructive`, and repeatable `--backfill entity.field=value`
flags. Library users can supply `RuntimeOptions.backfills` (`BTreeMap<String,
DataValue>`, keyed by `"<entity>.<field>"`).

### Database pool and TLS

`dadl-runtime` and `dadl dev` share the same PostgreSQL options through flags or
matching environment variables; explicit flags override environment variables, which
override defaults. Invalid numeric values, unknown TLS modes, and out-of-range options
fail startup with a clear configuration error and non-zero exit before binding or
starting Docker Compose/UI builds.

- `disable` uses `NoTls` (`SslMode::Disable`); `require` forces TLS encryption without
  certificate verification; `verify-full` forces TLS with certificate and hostname
  verification against system roots plus optional `--database-ca-cert`. There is no
  silent plaintext fallback. A CA certificate is accepted only with `verify-full`; a
  missing, unreadable, or malformed PEM fails startup.
- The adapter checks out pooled connections per operation, pins one connection for the
  lifetime of a transaction, and returns it on commit/rollback. Startup retries
  establish the initial connection with 200ms exponential backoff (capped at 2s);
  `dadl dev` uses a zero-retry reachability probe before deciding to run
  `docker compose`.
- Closed/broken pooled connections are discarded by `deadpool-postgres` recycling and
  replaced on the next operation (including after a PostgreSQL restart); in-flight
  transactions are not retried automatically. Runtime request execution remains
  uses independent sessions when supported by the storage adapter.

## Startup and schema synchronization

1. Load and analyze the model (`load_model` / `load_model_str`) with
   `dadl-analyzer`. Invalid documents abort startup with `RuntimeError::InvalidModel`
   containing diagnostics.
2. Validate plugin capabilities: feature-bearing models must include the resolved
   model plugins (`data-core`, `permissions`, `workflows`, `views`, `runtime-http`,
   `web-runtime` for views) and the adapter provider plugin matching
   `StoragePort::provider_ids()` (`storage:memory`/`storage:postgres`); otherwise
   startup fails with `RuntimeError::Config` naming the missing plugin. Normalized
   models persist resolved `plugins`/`plugin_lock`, so plugin changes participate in
   canonical model comparison.
3. Read `storage.schema_state()`.
4. Compare the parsed model with the active model after normalizing `version` to `0`
   (`canonical_without_version`). Identical content skips migration and reuses the
   active model (its stored version is kept).
5. When the model is new or changed, the runtime sets target `version` to
   `active.version + 1` (or keeps the parsed version for initial bootstrap), plans with
   `SchemaPlanner::plan_with_backfills(current, target, &options.backfills)`, and
   applies the plan with `ApplyOptions { allow_destructive }`.
6. Schema or migration failures abort startup (`RuntimeError::Storage`); the runtime
   does not serve requests when startup fails.
7. Build per-entity computed runtimes for the effective model.

`Runtime::schema_state()` exposes the active model and migration history for
operational checks and tests.

### Model hot reload

`Runtime::reload_model(model)` compares canonical content (ignoring version); if
changed it locks the base storage, bumps target version to `active.version + 1`,
plans/applies schema changes with the runtime's stored backfill/allow-destructive
options, rebuilds computed runtimes, and atomically swaps model/computed snapshots.
Errors leave the previous model serving.

With `--watch-model` (or `dadl dev --watch`) runtime spawns a background task polling
`--model` every `--watch-model-interval-seconds` (default `1`): unchanged content is
ignored, invalid/partially-written files are skipped until the next change, and valid
changes invoke `reload_model`. The task uses a weak runtime reference and stops when
runtime state is dropped. The watcher uses the standard analyzer registry; models
needing external `--plugin-dir` packages still start via `dadl` plugin-aware validation
and require restart for plugin-set changes affecting custom sections.

## Authentication and permissions

When the active model declares a root `permissions` section, every entity endpoint
enforces role-based policies:

- The client sends `X-DADL-Actor: <uuid>` identifying a record in
  `permissions.user_entity`.
- The runtime resolves the actor record through `StoragePort`, follows `role_field`
  (a reference) to the role entity, reads `role_name_field`, and compares that role
  name with the entity/action policy role list. `*` matches any authenticated actor
  with a resolvable role.
- Action mapping: list/read/query require `read`; create requires `create`; patch
  requires `update`; delete requires `delete`. `/health` and `/api/model` stay open.
- If `permissions` is present, actions or entities omitted from `policies` are denied
  by default. If `permissions` is absent, entity endpoints keep the existing open
  behavior and ignore `X-DADL-Actor`.
- Missing, malformed, or unknown actor returns `401 UNAUTHENTICATED`; missing policy,
  missing role, or role mismatch returns `403 FORBIDDEN`. Denied requests do not mutate
  data.
- Actor and role records must be seeded before serving with permissions enabled (for
  example directly through the storage adapter or SQL); the runtime does not expose an
  unauthenticated bootstrap endpoint.
- Changing permissions changes model content: runtime startup bumps the active model
  revision and applies a schema plan with no entity/field changes.

### Record-level `where` conditions

- When an action policy declares `where`, runtime evaluates it against each record with
  stored fields, reference objects (`id` plus resolved target fields), `actor {id,
  role}`, and `record_id`. Evaluation failures deny access (fail closed).
- Single read/update/delete return `403 FORBIDDEN` when the condition is false; update
  and delete evaluate the condition inside the transaction against the current record
  after version verification.
- List and query pass the condition and resolved actor to storage via `QueryPolicy`;
  PostgreSQL translates it into parameterized SQL `WHERE` and memory storage evaluates
  it per row in parity mode before counting/paginating. Per-row null/error evaluations
  fail closed (excluded); invalid/non-boolean policy expressions return
  `400 INVALID_QUERY`. Runtime no longer fetches all rows to filter in memory.
- Role checks run before record conditions; actions without `where` allow all records.

### Field-level `fields` allowlists

- On `read` (including list/query responses), `fields` masks both stored `fields` and
  `computed` maps to the listed names; `id`, `version`, and `extra` remain. Filters and
  sorts on non-listed fields return `403 FORBIDDEN`. List/query also pass a storage
  `Query` projection containing allowed stored fields plus root stored fields referenced
  by computed expressions, so adapters (PostgreSQL SELECT lists) omit unrelated hidden
  columns while computed values still evaluate correctly; single-record reads keep
  full-record fetch plus response masking for policy evaluation.
- On `create`/`update`, client-supplied fields outside `fields` return `403 FORBIDDEN`
  before mutation; workflow `set` assignments still apply afterwards. Create/update
  responses are masked by the entity's read `fields` list for the actor role when one is
  defined.
- Legacy role-list policies without `fields` keep full field access.

## Workflow enforcement

When the active model declares a `workflows.<entity>` state machine:

- **Create:** if the workflow enum field is omitted or null, the runtime stores the
  workflow `initial` state; supplying `initial` explicitly is accepted; supplying any
  other state returns `422 WORKFLOW_VIOLATION`.
- **Update:** patches that do not touch the workflow field proceed normally; patching
  the same state is a no-op; changing to a valid enum state requires a declared
  `(from, to)` transition from the stored state, otherwise the API returns
  `409 INVALID_TRANSITION`. Unknown enum strings remain `422 CHECK_VIOLATION`.
- **Transition roles:** when a transition declares `roles`, the resolved actor role
  from `permissions` (`X-DADL-Actor`) must match a listed role or `*`, otherwise
  `403 FORBIDDEN` (missing actor `401 UNAUTHENTICATED`).
- **Transition guards:** when a transition declares `guard`, runtime evaluates it
  after transition lookup and role checks against the proposed record (current stored
  fields merged with the patch and transition `set` values), resolved reference
  objects, `actor {id, role}`, and `record_id`. A false, non-boolean, or erroring guard
  returns `422 WORKFLOW_VIOLATION` and rolls back without mutation. Reference fields
  use null-shaped objects when null, so guards typically check `assignee.id != null`.
- **Transition actions:** `set` literal assignments are applied atomically to the
  patch, overriding supplied values for those target fields. Entries using
  `{ expression: "<expr>" }` are then evaluated in target field-name order against the
  proposed record (including literals and earlier expressions), reference objects,
  `actor {id, role}`, and `record_id`; results are converted to the target field type
  (string/enum, integer, decimal, boolean, date, datetime; null allowed) and inserted
  into the patch/proposed record before guard evaluation. Expression errors or type
  mismatches return `422 WORKFLOW_VIOLATION` and roll back without mutation.
- **Audit history:** each successful state-changing transition appends an audit entry
  in the same transaction as the update; failed/rolled-back attempts and non-transition
  patches create no entry. Entries store `id`, entity, record id, `from`/`to` states,
  optional actor id/role, and `occurred_at`.
- Workflow validation/version checks happen inside the update transaction after
  optimistic-concurrency version verification. Changing workflow content bumps the
  active model revision with no structural schema changes.

The model endpoint is also the source of declarative UI pages (`views`: navigation,
table/form/card pages, filters, actions, and `visible_when` conditions) for the web
runtime; the React runtime in `apps/web-runtime` consumes `/api/model` and the entity
endpoints documented below. See `docs/web-runtime.md` for running the UI and static
hosting.

When `--web-dir <dir>` is passed, the runtime serves the built web assets from that
directory while API routes keep precedence. If `<dir>/404.html` exists, unknown non-API
paths return that file with `404 Not Found` (used by declarative static sites); otherwise
unknown paths fall back to `index.html` for SPA clients. Startup fails if the directory
does not exist. Library callers can use `Runtime::router_with_web_dir`.

## Production security

### Bearer token authentication

When `--token-secret` (or env `DADL_AUTH_SECRET`) is configured, entity endpoints
require `Authorization: Bearer <token>` instead of `X-DADL-Actor` (the actor header
cannot bypass token auth). Tokens are compact HMAC-SHA256 tokens
`dadl1.<base64url(payload)>.<base64url(signature)>` with payload `sub` (actor user
UUID) and optional `exp` Unix seconds; invalid, tampered, unknown-actor, or expired
tokens return `401 UNAUTHENTICATED`. `/health`, `/api/model`, and `/metrics` stay open. When no
secret is configured, existing `X-DADL-Actor`/open-model behavior is unchanged.

Issue a token with the CLI:

```bash
cargo run -p dadl-cli -- token --actor 33333333-3333-3333-3333-333333333333 \
  --secret "$DADL_AUTH_SECRET" --ttl-seconds 3600
# or: DADL_AUTH_SECRET=... dadl token --actor <uuid>
```

Use it on entity requests: `Authorization: Bearer <token>`. TTL `0` issues an
immediately expired token (useful in tests); library callers can use
`dadl_runtime::issue_actor_token(secret, actor_uuid, ttl_seconds)`. Tokens now carry
`jti` and `typ` (`access`/`refresh`); older tokens without `typ` are treated as access
tokens. `dadl token --refresh ...` / `issue_refresh_token` issues a refresh token.

- `POST /api/auth/refresh` with `{"refresh_token":"..."}` verifies a non-revoked
  refresh token, revokes it (single-use rotation), and returns
  `{token_type:"Bearer", access_token, refresh_token, expires_in, actor_id}` using
  configured TTLs. Refresh tokens are rejected on entity endpoints; invalid/expired/
  revoked tokens return `401 UNAUTHENTICATED`; without `--token-secret` it returns
  `501 UNSUPPORTED_CAPABILITY`.
- `POST /api/auth/revoke` with a valid access `Authorization: Bearer <token>`
  revokes the token and its `jti` (local set + durable storage), persisting
  `h:<sha256(token)>` / `j:<jti>` entries through `StoragePort::revoke_token`
  (`InMemoryStorage` transactional state and PostgreSQL `_dadl.revoked_tokens`) and
  returns `204`. Refresh rotation also durably revokes the consumed refresh token.
  Auth checks static `--revoked-token`/`DADL_AUTH_REVOKED_TOKENS`, the local set, and
  storage `is_token_revoked`, so revocations survive runtime restarts and are shared
  by replicas using the same PostgreSQL app schema.
- OIDC/JWKS: pass `--oidc-jwks-file`, `--oidc-jwks-url`, or `--oidc-discovery-url`
  (plus optional `--oidc-issuer`/`--oidc-audience`/`--oidc-jwks-cache-seconds`).
  Discovery fetches `/.well-known/openid-configuration`, validates discovery
  `issuer` when configured, and resolves `jwks_uri`. Entity requests accept RS256
  JWTs signed by a matching RSA JWK `kid` (validated `exp`, optional `nbf`,
  configured `iss`/`aud`, UUID `sub`), selected when the token is not a `dadl1` HMAC
  token. Remote JWKS is cached for the configured TTL (default 300s; `0` disables)
  and a verification failure triggers one forced refresh retry for rotated keys.
  Startup fails on malformed files or invalid/non-http(s) OIDC URLs; fetch/parse
  failures reject auth with `503 OIDC_PROVIDER_ERROR` or `401 UNAUTHENTICATED`.
- Identity hints: `GET /api/auth/me` returns `{authenticated, actor_id, role,
  permissions_enabled, actions}`. For permissions-enabled models `actions` maps each
  declared entity policy action (`create`/`read`/`update`/`delete`) to `{allowed,
  fields}` static role hints (no per-record `where` evaluation). Missing/unknown actor
  credentials return HTTP 200 with `authenticated:false` (and denied hints/fields),
  while permissionless models return `permissions_enabled:false` and empty actions.
- OIDC authorization-code login: configure `--oidc-client-id` and
  `--oidc-redirect-uri` plus either explicit `--oidc-authorization-endpoint` and
  `--oidc-token-endpoint` or `--oidc-discovery-url` (a JWKS source is still required
  to verify returned access tokens). Optional `--oidc-client-secret` stays server-side.
  `GET /api/auth/oidc/config` returns public `{enabled, issuer,
  authorization_endpoint, client_id, redirect_uri, scopes, response_type,
  code_challenge_method}` or `{enabled:false}`. `POST /api/auth/oidc/exchange` accepts
  `{code, code_verifier, redirect_uri}` (redirect must match configured) and performs
  the form POST token exchange server-side, returning `access_token` plus optional
  `refresh_token`/`id_token`/`token_type`/`expires_in`/`scope`; invalid requests return
  `400 INVALID_BODY`, configuration/discovery failures `502 OIDC_CONFIG_ERROR`, and
  token endpoint failures `502 OIDC_EXCHANGE_FAILED`.

### Dev endpoints disabled by default

`/api/dev/*` endpoints are registered only when `--dev-endpoints` is passed (or
`SecurityOptions.dev_endpoints = true` in library code / `dadl dev`, which enables
them for Studio). Otherwise all `/api/dev/*` requests return `404 NOT_FOUND`.

### Metrics endpoint

`GET /metrics` returns Prometheus text (`text/plain; version=0.0.4`)
with per-process HTTP observability counters:

- `dadl_http_requests_total` — handled requests (including errors/429s);
- `dadl_http_errors_total` — responses with status >= 400;
- `dadl_http_request_duration_seconds_sum` / `_count`;
- `dadl_rate_limited_requests_total` — requests rejected by the rate limiter;
- `dadl_entity_operations_total{operation="create|read|update|delete|list|query",result="ok|error"}`
  — storage operation outcomes;
- `dadl_storage_pool_connections{state="available|in_use|max"}` and
  `dadl_storage_pool_waiting_requests` — `StoragePort::pool_stats()` gauges
  (PostgreSQL deadpool status; zeros for adapters without a pool);
- `dadl_policy_decisions_total{entity,action,result="allowed|denied"}` — permission
  authorization decisions for permissions-enabled models (per-row storage query
  filtering is not counted per row);
- `dadl_build_info{runtime_version="..."} 1`.

Metrics are in-memory and reset on restart; `/metrics` is open (like `/health` and
`/api/model`) and exempt from rate limiting so scrapes remain available under load.

### CORS allowlist

Pass repeatable `--cors-origin http://localhost:5174` flags (or
`DADL_CORS_ORIGINS=http://localhost:5174,https://app.example`). Listed origins receive
`Access-Control-Allow-Origin` and preflight `OPTIONS` succeeds for API methods
(GET/POST/PATCH/DELETE/OPTIONS) and headers; unlisted origins receive no CORS header.
`*` allows any origin (credentials are not enabled). Invalid origins fail runtime
startup with a configuration error.

### Rate limiting

Set `--rate-limit-rps <n>` to enable an in-memory token-bucket limiter (capacity =
`n`, refill `n`/second). Excess requests return HTTP `429` JSON
`{"error":{"code":"RATE_LIMITED","message":"rate limit exceeded"}}`. Unset or `0`
disables limiting. By default there is one global bucket; add
`--rate-limit-per-ip` to keep independent buckets keyed by the first
`X-Forwarded-For` hop, then `X-Real-IP`, then the TCP peer address
(`ConnectInfo<SocketAddr>`), falling back to `global` when none are available. Stale
per-IP buckets are pruned and the map is bounded. Per-IP keying trusts proxy headers,
so only enable `--rate-limit-per-ip` behind a trusted reverse proxy.

With PostgreSQL storage, add `--rate-limit-shared` (`DADL_RATE_LIMIT_SHARED`) to use
`_dadl.rate_limits` shared token buckets atomically via `StoragePort::take_rate_limit`
instead of process-local memory: capacity/refill follow `rate_limit_rps`, denied
requests do not drain tokens, and multiple runtime instances using the same app schema
share limits. Startup rejects shared mode without a positive `--rate-limit-rps` or a
non-PostgreSQL adapter; custom adapters returning `None` fall back to the local bucket.

### HTTP TLS termination

Pass `--tls-cert <pem>` and `--tls-key <pem>` (PEM cert chain + PKCS#8 private key; env
`DADL_TLS_CERT`/`DADL_TLS_KEY`) to serve HTTPS directly from the runtime listener using
native-tls/`tokio-native-tls`; both must be present and parse at startup or startup fails
with a configuration error. Handshake failures are isolated per connection. With either
flag unset the runtime serves plain HTTP as before; cert/key changes require restart (the
model watcher does not reload TLS material).

## Developer endpoints (local Studio)

When enabled with `--dev-endpoints` (or automatically by `dadl dev`), the runtime
exposes local dev endpoints consumed by DADL Studio (`docs/studio.md`). They are
independent of the active model permissions and `X-DADL-Actor`. By default they are
unauthenticated for local workflows; set `--dev-token <token>` (or env
`DADL_DEV_TOKEN`, or `DADL_DEV_TOKEN` for `dadl dev`) to require
`Authorization: Bearer <token>` on all `/api/dev/*` requests (`401 UNAUTHENTICATED`
on missing/wrong token; empty token fails startup config). Do not expose dev endpoints
publicly without an access boundary.

| Method | Path | Request / response |
|---|---|---|
| `GET` | `/api/dev/templates` | `{templates: [{name, description, source}]}` |
| `POST` | `/api/dev/check` | `{source, format?}` -> `{valid, diagnostics, model, inspect}` |
| `POST` | `/api/dev/graph` | `{source, format?}` -> `{valid, diagnostics, graph, error?}` |
| `POST` | `/api/dev/eval` | `{source, format?, entity, expression, context?}` -> `{valid, diagnostics, result, error}` |
| `POST` | `/api/dev/complete` | `{source, format?, line, column}` -> `{valid, diagnostics, completions}` |
| `POST` | `/api/dev/trace` | `{source, format?, entity, context?}` -> `{valid, diagnostics, trace, error}` |
| `POST` | `/api/dev/migrate/preview` | `{source, format?, backfills?}` -> `{valid, diagnostics, up_to_date, active_version, migrations, plan}` |
| `POST` | `/api/dev/migrate/apply` | `{source, format?, backfills?, allow_destructive?}` -> preview fields + `{applied, migration}` |

`format` accepts `yaml`/`yml` (default) or `json`. Invalid models return HTTP 200 with
`valid:false` and diagnostics; malformed requests return HTTP 400 with
`{error:{code,message}}` (`INVALID_JSON`, `INVALID_BODY`, `INVALID_FORMAT`). See
`docs/studio.md` for response details.

## HTTP endpoints

| Method | Path | Purpose | Success |
|---|---|---|---|
| `GET` | `/health` | Liveness | `200 {"status":"ok"}` |
| `GET` | `/api/auth/oidc/config` | Public OIDC login config or `{"enabled":false}` | `200` JSON |
| `POST` | `/api/auth/oidc/exchange` | Server-side authorization-code + PKCE token exchange | `200` tokens / `400`/`502` |
| `GET` | `/api/auth/me` | Current actor identity and static entity/action permission hints | `200` JSON |
| `GET` | `/api/model` | Effective active `ApplicationModel` (including `views`) | `200` model JSON |
| `GET` | `/api/entities/{entity}` | List with `?limit=&offset=` (defaults 50/0) | `200` page |
| `POST` | `/api/entities/{entity}` | Insert record | `201` record |
| `POST` | `/api/entities/{entity}/query` | Typed filtered/sorted page | `200` page |
| `GET` | `/api/entities/{entity}/{id}` | Read record | `200` record |
| `GET` | `/api/entities/{entity}/{id}/history` | Paged workflow transition history (`?limit=&offset=`, oldest-first; `?format=csv` export) | `200` page/CSV |
| `PATCH` | `/api/entities/{entity}/{id}` | Optimistic update | `200` record |
| `DELETE` | `/api/entities/{entity}/{id}?version=n` | Optimistic delete | `204` |

### Record JSON

Responses use:

```json
{
  "id": "uuid",
  "version": 1,
  "extra": {"tag": "vip"},
  "fields": {"title": "Fix bug", "status": "open"},
  "computed": {"display": "Fix bug [open]", "assignee_label": "Unassigned"}
}
```

- Create body: `{ "fields": { ... }, "extra": { ... } }` (`extra` defaults to `{}`).
- Patch body: `{ "version": n, "fields": { ... }, "extra": { ... } }` (`fields`
  optional; `extra` when present replaces the stored extra JSON).
- Delete requires the `version` query parameter.
- List returns `{ "items": [...], "total": n, "limit": l, "offset": o }` with computed
  fields on each item.
- `GET /api/entities/{entity}/{id}/history?limit=&offset=` returns the same page shape
  with items `{ "id", "entity", "record_id", "from", "to", "actor_id", "actor_role",
  "occurred_at" }` ordered oldest-first. Unknown entity/record returns `404 NOT_FOUND`;
  with permissions enabled, read authorization and record `where` conditions apply
  (401/403).
- `GET /api/entities/{entity}/{id}/history?format=csv&limit=&offset=` exports the same
  paginated, oldest-first rows as an RFC-4180 CSV attachment
  (`text/csv; charset=utf-8`, `Content-Disposition: attachment`) with header
  `id,entity,record_id,from,to,actor_id,actor_role,occurred_at`. `format` accepts
  `json` (default) or `csv`; other values return `400 INVALID_QUERY`.
- Audit retention: when `--audit-retention-days` / `DADL_AUDIT_RETENTION_DAYS` is
  set, runtime startup opens a transaction, acquires the
  `workflow-audit-prune` maintenance lock (`StoragePort::try_acquire_maintenance_lock`;
  PostgreSQL uses transaction advisory locks keyed by app id + lock name), and calls
  `StoragePort::prune_workflow_audit(days)` to delete older `_dadl.workflow_audit`
  rows (in-memory and PostgreSQL adapters implement it) before serving; when another
  replica holds the lock the transaction rolls back and pruning is skipped cleanly,
  while prune errors roll back and fail startup. When
  `--audit-retention-interval-seconds` is non-zero (default `3600`; `0` disables),
  runtime also spawns a background tokio task that runs the same transactional
  coordinated prune on each interval, ignores per-tick errors and retries next tick,
  and stops when runtime state is dropped. Unset retention days leaves audit rows
  untouched.

### Typed query body

`POST /api/entities/{entity}/query` accepts:

```json
{
  "filters": [
    {"field": "status", "op": "eq", "value": "in_progress"},
    {"field": "assignee", "op": "isnull", "value": true}
  ],
  "sort": [{"field": "title", "direction": "asc"}],
  "limit": 50,
  "offset": 0
}
```

- Filters accept both stored and declared computed fields (type-checked against the
  declared field type), are ANDed, and support `eq`, `ne`, `lt`, `lte`, `gt`, `gte`,
  `in` (array value), and `isnull` (boolean, default `true`).
- `sort` entries accept `asc` (default) or `desc` on stored or computed fields;
  null ordering matches memory semantics (ASC nulls first, DESC nulls last).
- `limit`/`offset` must be non-negative integers in `u32` range.
- Unknown fields, unknown operators, wrong literal types, or bad pagination return
  `400 INVALID_QUERY`; computed fields remain non-writable (`400 SCHEMA_CONFLICT`).

## JSON type mapping

| DADL type | Response JSON | Request JSON |
|---|---|---|
| `string`, `email`, `text`, `enum` | string | string |
| `integer` | number | number |
| `decimal` | string (precision preserved) | string or number |
| `boolean` | boolean | boolean |
| `date` | string | string |
| `datetime` | string | string |
| `reference` | UUID string | UUID string |
| null | `null` | `null` |

`extra` is opaque JSON and is returned as stored (default `{}`). Unknown fields and
computed fields are rejected on writes with `400 SCHEMA_CONFLICT`. Missing required
fields and constraint violations map to structured 422 errors.

## Computed-field evaluation

- Computed expressions are compiled per entity at startup; dependency chains among
  computed fields are evaluated in topological order.
- Stored fields become evaluation context values. Reference fields are resolved by
  reading the target record from storage recursively (depth limit 8).
- Null, missing, or cyclic references evaluate to a null-shaped object for the target
  entity, so nested paths like `assignee.name` yield `null` and `coalesce` can apply
  fallbacks. Cycles are guarded per `(entity, id)` path.
- Results are attached under `computed` in create/read/update/list/query responses;
  they are never stored or materialized.
- Query filters/sorts on computed fields are evaluated before pagination/total:
  PostgreSQL pushes expressions (including reference paths and dependencies) into
  parameterized SQL; in-memory storage evaluates the same dependency graph per row.
- Writes containing computed fields are rejected (`400 SCHEMA_CONFLICT`).

## Error responses

All errors use:

```json
{"error": {"code": "INVALID_QUERY", "message": "unknown query field `nope`"}}
```

| Status | Codes |
|---|---|
| `400` | `INVALID_QUERY`, `SCHEMA_CONFLICT`, `INVALID_BODY`, `INVALID_JSON`, `INVALID_ID` |
| `401` | `UNAUTHENTICATED` |
| `403` | `FORBIDDEN` |
| `404` | `NOT_FOUND` |
| `409` | `UNIQUE_VIOLATION`, `FOREIGN_KEY_VIOLATION`, `CONCURRENCY_CONFLICT`, `MIGRATION_REQUIRED`, `INVALID_TRANSITION` |
| `422` | `NOT_NULL_VIOLATION`, `CHECK_VIOLATION`, `WORKFLOW_VIOLATION` |
| `429` | `RATE_LIMITED` |
| `501` | `UNSUPPORTED_CAPABILITY` |
| `500` | `ADAPTER_FAILURE`, `COMPUTED_EVALUATION_ERROR`, `RUNTIME_ERROR` |

## Issue Tracker vertical slice

`examples/issue-tracker/dadl.yaml` and `.json` declare five entities (`role`, `user`,
`project`, `issue`, `comment`) with computed fields:

```yaml
# issue
display:
  type: string
  computed: 'concat(title, " [", coalesce(status, "open"), "]")'
assignee_label:
  type: string
  computed: 'coalesce(assignee.name, "Unassigned")'
project_label:
  type: string
  computed: 'coalesce(project.name, "No project")'
# project
owner_label:
  type: string
  computed: 'coalesce(owner.name, "Unassigned")'
# comment
author_label:
  type: string
  computed: 'coalesce(author.name, "Anonymous")'
summary:
  type: string
  computed: 'concat(coalesce(author.name, "Anonymous"), ": ", body)'
```

`issue` references `assignee` (user) and `project` and has optional `priority`
(`low`/`medium`/`high`, default `medium`); `project` references `owner` (user);
`comment` references `issue` and `author` (user). They declare role-based `permissions`
(`admin`/`member` policies for all five entities) and an `issue.status` workflow: new
issues start in `open`, `open -> in_progress` and `in_progress -> done` are allowed for
`admin`/`member`, and `open -> done` is admin-only; done transitions set
`resolution: done`. Views define 13 pages across Issues, Projects, Comments, Users,
and Roles. Seed an `admin`/`member` role and a user assigned to a role before calling
entity endpoints, then send its UUID in `X-DADL-Actor`. Health and model reads stay
open:

```bash
curl -s localhost:3000/health
curl -s localhost:3000/api/model
curl -s -X POST localhost:3000/api/entities/issue \
  -H 'content-type: application/json' \
  -H 'X-DADL-Actor: 00000000-0000-0000-0000-000000000000' \
  -d '{"fields":{"title":"Fix bug"}}'
```

The integration tests (`crates/dadl-runtime/tests/runtime_api.rs` and
`postgres_runtime.rs`) seed actor/role records and cover role/user/issue creation,
computed values, workflow initialization/transitions/actions and refusals, update with
version checks, filtered/sorted queries, delete, permission 401/403 enforcement with
unchanged data, identical restart skipping migration, model upgrade bumping revision,
and PostgreSQL startup failure rollback. The expanded entities are covered by analyzer,
CLI parity/inspect, and PostgreSQL schema validation tests.

## Known limitations and follow-ups

- Auth supports HMAC access/refresh tokens, static/local/storage-backed durable
  revocation, local OIDC/JWKS verification, remote OIDC discovery/JWKS fetch+caching,
  and hosted-IdP OIDC authorization-code login redirect with server-side exchange.
  Runtime supports optional HTTPS termination and PostgreSQL-backed shared rate
  limiting; no Studio visual editor. Per-IP in-memory rate limiting is
  available via `--rate-limit-per-ip`; permissions use `Authorization: Bearer` when a
  token secret or OIDC JWKS is configured, otherwise `X-DADL-Actor`. The React web
  runtime lives in `apps/web-runtime`
  (`docs/web-runtime.md`). Record `where` conditions are pushed into storage queries
  (Postgres SQL/in-memory); list/query `fields` allowlist projections are pushed into
  storage SELECTs and responses are always masked.
- Workflows support static transitions, role restrictions, literal/non-literal `set`
  actions, boolean transition guards, durable transition audit history,
  retention/pruning with PostgreSQL transaction-advisory coordination across
  replicas, CSV export, and card History/Export CSV UI.
- Computed query filter/sort pushdown and materialized computed field storage are
  implemented for both adapters (virtual fields remain the default).
- PostgreSQL requests use independent per-request storage sessions over the connection
  pool (pool size bounds concurrency); `InMemoryStorage` remains serialized by the
  runtime mutex. Optional in-process TLS termination (`--tls-cert`/`--tls-key`) and
  PostgreSQL-backed shared rate limiting are available.
- Backfill values and destructive opt-in are available through the `dadl migrate`
  preview/apply CLI (`--dry-run`, `--allow-destructive`, `--backfill`) and the Studio
  Schema migrations panel/runtime dev migration endpoints.
