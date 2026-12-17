## Goal

Implement the first DADL Runtime HTTP API (`dadl-runtime`) over the Data Engine and
deliver an end-to-end Issue Tracker vertical slice: load and analyze a `dadl.yaml`
model, synchronize its schema to storage, expose transactional CRUD and typed query
endpoints with consistent JSON errors, and evaluate declared computed fields (including
same-entity chains and nested reference paths) on record responses.

## Context

Language/analyzer, Expression/Dependency Engines, Data Engine port, in-memory and
PostgreSQL adapters, schema planner with backfill transformations, stable ids, and
computed-field syntax are implemented. There is no runtime server or HTTP API yet, and
computed fields are not evaluated into responses.

This change adds a `dadl-runtime` crate (library + binary) using `axum` + `tokio`,
backed by `StoragePort` (PostgreSQL for the real vertical slice; in-memory for
deterministic API tests). The existing `examples/issue-tracker` description is extended
with computed fields and exercised end-to-end against PostgreSQL.

## In scope / out of scope

### In scope

- New crate `crates/dadl-runtime` with library API (`Runtime`, `RuntimeOptions`,
  `RuntimeError`, `router`) and binary `dadl-runtime`.
- Model bootstrap: load/analyze YAML/JSON via `dadl-analyzer`; reconcile with active
  stored `ApplicationModel`:
  - identical content ignoring model revision version -> skip migration;
  - changed/new content -> bump stored model revision, build plan with existing
    `SchemaPlanner` (optional backfill values, destructive opt-in via options), apply
    via `StoragePort`, fail startup on migration errors.
- Computed field evaluation on API read responses:
  - compile per-entity computed expressions with `dadl-expressions` and build
    `DependencyGraph` per entity;
  - build evaluation context from stored record values; resolve reference fields
    recursively from storage (cycle/depth guarded, null object fallback) so nested
    paths like `assignee.name` evaluate;
  - evaluate computed fields in dependency order; attach results in response
    `"computed"` object; writes reject computed fields.
- HTTP API (`axum`):
  - `GET /health`, `GET /api/model`;
  - `GET /api/entities/{entity}?limit=&offset=` list;
  - `POST /api/entities/{entity}` insert `{ "fields": {...}, "extra"?: {...} }`;
  - `GET /api/entities/{entity}/{id}` read;
  - `PATCH /api/entities/{entity}/{id}` update `{ "version": n, "fields"?: {...}, "extra"?: ... }`;
  - `DELETE /api/entities/{entity}/{id}?version=n` delete;
  - `POST /api/entities/{entity}/query` typed filters (`eq/ne/lt/lte/gt/gte/in/isnull`
    ANDed), sort, limit/offset returning `{items,total,limit,offset}`;
  - mutations wrapped in StoragePort transactions (begin/commit/rollback).
- JSON mapping for stored fields by model type (decimal as string, UUID/date strings,
  null, booleans, integers), computed values, extra JSON; request parsing/validation
  with typed errors.
- Structured API error JSON `{ "error": { "code", "message", "details"? } }` with stable
  HTTP status mapping for `DataError` variants and request errors.
- Binary CLI flags (`--model`, `--database-url`, `--app-id`, `--bind`,
  `--allow-destructive`) using PostgreSQL adapter.
- Issue Tracker example update: computed `display` (`title + " [" + coalesce(status,"open") + "]"`)
  and `assignee_label` (`coalesce(assignee.name, "Unassigned")`) in YAML/JSON; API
  integration tests against in-memory and real PostgreSQL demonstrating create/read/
  update/query/delete with computed fields.
- Documentation `docs/runtime.md`; README link/usage; `docs/data-engine.md` status
  update (runtime computed evaluation implemented; materialization/filter pushdown
  still deferred).

### Out of scope

- Authentication, authorization/permissions, CORS, TLS, rate limiting.
- Workflows/state transition enforcement (status enum remains regular field).
- UI Runtime/Studio, frontend app, OpenAPI generation.
- Computed filtering/sorting/materialization/pushdown (still rejected by Data Engine).
- Connection pooling/reconnect; uses one PostgreSQL client connection.
- Concurrent request scaling beyond mutex-serialized single runtime storage handle.

## Acceptance criteria

- [ ] Workspace includes `dadl-runtime`; `cargo metadata --no-deps` lists it; tests pass.
- [ ] Startup loads/analyzes model, applies initial/changed schema plan to storage, skips identical model, and handles migration errors without starting.
- [ ] HTTP endpoints (`/health`, `/api/model`, CRUD, list, query) return documented status codes/bodies and wrap mutations in transactions.
- [ ] `POST /query` supports typed filters (`eq/ne/lt/lte/gt/gte/in/isnull`), sort, pagination; invalid queries/fields return 400 `INVALID_QUERY`; computed fields rejected for writes/queries.
- [ ] Record responses include stored `fields` and evaluated `computed` map; computed chains and nested reference paths (`assignee.name`, `coalesce`) evaluate correctly; null references yield null-object fallback safely.
- [ ] JSON data mapping preserves decimal precision (string), UUID/date strings, extra JSON, and returns structured error JSON with stable status codes.
- [ ] Issue Tracker example includes computed fields and passes a full CRUD/query/delete vertical slice in-memory and against real PostgreSQL (with model-restart idempotence).
- [ ] Documentation `docs/runtime.md`, README, and `docs/data-engine.md` updated.
- [ ] Existing 107 workspace tests remain green; new runtime tests pass; fmt/clippy/SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-runtime-api`: Runtime model bootstrap/synchronization, computed-field evaluation
  on reads, HTTP CRUD/list/query endpoints, JSON mapping, transactions, and error
  mapping.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- HTTP framework `axum` 0.8 + `tokio`; runtime uses existing `StoragePort` via
  `Box<dyn StoragePort>` behind a `tokio::sync::Mutex`.
- Runtime schema revision uses `ApplicationModel.version` as stored revision: target
  content differing from active bumps `version = active.version + 1`; unchanged
  content keeps active model. This preserves `_dadl.model_versions` uniqueness.
- Decimal values are serialized as JSON strings in API responses; request parsing
  accepts string/number for decimal fields.
- `examples/issue-tracker/dadl.yaml` and `.json` gain two computed fields (`display`,
  `assignee_label`) and remain equivalent for CLI tests.
