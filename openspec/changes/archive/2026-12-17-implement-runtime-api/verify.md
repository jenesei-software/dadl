# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: Cargo.toml, Cargo.lock, crates/dadl-runtime/**, examples/issue-tracker/**, docs/runtime.md, docs/data-engine.md, README.md

Planning fingerprint: `sha256:c0e2a45055cd571eb95149aae427f29ae5595b87e342fc9c0227cfdb9cec176c`

Implementation fingerprint: `sha256:91c6fd2cec92e226e4f512433d0db2a5dcbb147a027e988f78fa1d13835cc36b`

## Acceptance criteria

- [x] Workspace includes `dadl-runtime`; `cargo metadata --no-deps` lists it; tests pass - evidence: metadata lists `dadl-runtime`; workspace tests pass (114 total).
- [x] Startup loads/analyzes model, applies initial/changed schema plan to storage, skips identical model, and handles migration errors without starting - evidence: `startup_schema_sync_skips_identical_and_upgrades_model` covers initial v1, identical restart skipping migration while retaining data, model upgrade bumping active version 1 -> 2 with new field/computed expression, and invalid model diagnostics; `startup_migration_failure_aborts_and_backfills_can_be_configured` covers failed migration keeping active v1 plus `RuntimeOptions.backfills` success; PG test covers identical restart, upgrade, and failing startup keeping active v2.
- [x] HTTP endpoints (`/health`, `/api/model`, CRUD, list, query) return documented status codes/bodies and wrap mutations in transactions - evidence: `health_and_model_endpoints` and `issue_tracker_crud_computed_query_lifecycle` (201/200/204/400/404/409/422); mutation helpers begin/commit/rollback transactions; PG vertical slice exercises same endpoints.
- [x] `POST /query` supports typed filters (`eq/ne/lt/lte/gt/gte/in/isnull`), sort, pagination; invalid queries/fields return 400 `INVALID_QUERY`; computed fields rejected for writes/queries - evidence: in-memory lifecycle tests eq/isnull/in filters, sort, pagination and invalid field/computed/operator/literal/pagination/sort cases all 400 INVALID_QUERY; PATCH computed field returns 400 SCHEMA_CONFLICT.
- [x] Record responses include stored `fields` and evaluated `computed` map; computed chains and nested reference paths (`assignee.name`, `coalesce`) evaluate correctly; null references yield null-object fallback safely - evidence: `computed_chains_nested_references_and_cycles_evaluate` verifies user.team chain (`owner_team` Core), computed dependency chain (`label` Ship / Alice), orphan null fallbacks (Nobody/No team/Unknown / Nobody), and self-reference cycle read succeeds; issue tracker example verifies `display` and `assignee_label`; PG verifies persisted computed reads after restart.
- [x] JSON data mapping preserves decimal precision (string), UUID/date strings, extra JSON, and returns structured error JSON with stable status codes - evidence: `json_type_mapping_round_trips_and_reports_errors` verifies decimal string precision (`12.3400`, `5.50`), numeric request (`99.5`), date/datetime/boolean/integer/email round-trip, extra JSON, malformed JSON INVALID_JSON, bad decimal/date CHECK_VIOLATION, missing required NOT_NULL_VIOLATION, duplicate UNIQUE_VIOLATION, unknown entity NOT_FOUND; lifecycle covers CONCURRENCY_CONFLICT/SCHEMA_CONFLICT/INVALID_BODY.
- [x] Issue Tracker example includes computed fields and passes a full CRUD/query/delete vertical slice in-memory and against real PostgreSQL (with model-restart idempotence) - evidence: `examples/issue-tracker/dadl.yaml` and `.json` carry `display`/`assignee_label`; CLI YAML/JSON checks and 11 CLI tests pass; `runtime_api` lifecycle test and `postgres_issue_tracker_vertical_slice_and_restarts` with `DADL_TEST_DATABASE_URL` pass.
- [x] Documentation `docs/runtime.md`, README, and `docs/data-engine.md` updated - evidence: new `docs/runtime.md` documents endpoints/body shapes/query ops/type mapping/computed evaluation/error table/binary flags/Issue Tracker walkthrough; README links runtime and usage; `docs/data-engine.md` §8.1/§9 updated.
- [x] Existing 107 workspace tests remain green; new runtime tests pass; fmt/clippy/SDD checks pass - evidence: `cargo test --workspace` with PostgreSQL env reports 114 passed; `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and SDD checks pass.

## OpenSpec scenarios

### dadl-runtime-api

- [x] Model bootstrap and schema synchronization / Initial model applies schema - evidence: `startup_schema_sync_skips_identical_and_upgrades_model` and PG vertical slice assert initial migration applied and active version 1.
- [x] Model bootstrap and schema synchronization / Identical restart skips migration - evidence: same in-memory test asserts migrations len stays 1 and data persists; PG test asserts migrations len stays 1 and existing issue computed fields persist.
- [x] Model bootstrap and schema synchronization / Invalid model or migration failure aborts startup - evidence: invalid model returns `RuntimeError::InvalidModel`; missing required fill returns `RuntimeError::Storage(ConstraintViolation NotNull)` in memory and PostgreSQL with failed migration record and previous active version preserved.
- [x] Computed-field evaluation on reads / Computed chains and nested references evaluate - evidence: `computed_chains_nested_references_and_cycles_evaluate` checks `owner_name`, `owner_team`, and `label`; Issue Tracker checks `display`/`assignee_label`.
- [x] Computed-field evaluation on reads / Null references evaluate safely - evidence: orphan task returns `Nobody`, `No team`, `Unknown / Nobody`; omitted actor status/assignee return `[open]`/`Unassigned`.
- [x] Computed-field evaluation on reads / Computed writes and predicates are rejected - evidence: PATCH computed `display` returns 400 SCHEMA_CONFLICT; query filters/sorts on computed `display` return 400 INVALID_QUERY without mutating data.
- [x] HTTP CRUD and list endpoints / CRUD lifecycle with transactions - evidence: `issue_tracker_crud_computed_query_lifecycle` exercises create/read/patch/list/delete statuses and persisted state; PG test exercises create/patch/query/read.
- [x] HTTP CRUD and list endpoints / Concurrency and validation errors - evidence: stale patch returns 409 CONCURRENCY_CONFLICT; invalid enum returns 422 CHECK_VIOLATION; state unchanged assertions pass.
- [x] Typed query endpoint / Filtered sorted page returns computed items - evidence: eq/in/isnull filter queries with sort/pagination return deterministic items and computed fields in memory and PG.
- [x] Typed query endpoint / Invalid query is rejected - evidence: loop over unknown/computed/bad-op/bad-literal/bad-sort/bad-pagination bodies asserts 400 INVALID_QUERY.
- [x] JSON data and error mapping / JSON type mapping round-trips - evidence: `json_type_mapping_round_trips_and_reports_errors` decimal/date/datetime/bool/int/email/extra assertions.
- [x] JSON data and error mapping / Error response shape and status mapping - evidence: all error assertions check `{error:{code,message}}` and mapped status for 400/404/409/422; mapper covers 501/500 branches.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 114 tests total
- `cargo test -p dadl-runtime` with env: runtime_api 6 passed, postgres_runtime 1 passed
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`: passed; `cargo test -p dadl-cli`: 11 passed
- `cargo metadata --no-deps`: lists `dadl-runtime`
- `cargo run -p dadl-runtime -- --help`: shows `--model`, `--database-url`, `--app-id`, `--bind`, `--allow-destructive`
- `node scripts/check-change-size.mjs`: passed (`1 change(s) within the budget`)
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. `--app-id` must match `model.application.id` because the PostgreSQL adapter validates the plan application id against its adapter app id; documented in `docs/runtime.md`.

## Residual gaps

- None for this change. Auth/permissions/CORS/TLS/rate limiting, workflows, UI/Studio/OpenAPI, computed filter/sort/materialization/pushdown, connection pooling/reconnect, and CLI backfill-value flags remain follow-ups per `clarify.md` and `docs/runtime.md`.
