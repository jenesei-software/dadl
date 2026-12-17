# Plan

## Approach

1. **New crate `crates/dadl-runtime`** with library modules and binary:
   - `error.rs`: `RuntimeError` (Io, InvalidModel, Storage, Computed, Bind) and HTTP
     `ApiError` mapping `DataError`/request errors to status/code/message JSON.
   - `runtime.rs`: `RuntimeOptions { allow_destructive, backfills }`, `Runtime` owning
     `Arc<Mutex<Box<dyn StoragePort>>>`, effective `ApplicationModel`, and per-entity
     computed runtimes; `Runtime::new(storage, model, options)` performs schema
     synthesis/revision handling and computed compilation.
   - `computed.rs`: entity TypeEnvironment builder (reference objects with visited
     guard), per-entity `DependencyGraph`, recursive record evaluation with depth/cycle
     fallback null objects, DataValue<->ExprValue conversions, computed JSON output.
   - `json.rs`: record/response serialization, `DataValue`<->JSON typed parsing,
     query body parsing to `Query`, computed/error JSON helpers.
   - `api.rs`: `router(runtime)` with axum handlers:
     `/health`, `/api/model`, list/create/read/patch/delete/query entity routes;
     mutation transaction wrapper; request extraction and ApiError responses.
   - `main.rs`: clap CLI flags; load model via analyzer; PostgresStorage::connect;
     Runtime::new; bind TcpListener and axum::serve.
2. **Analyzer model loading helper** in runtime: read file, determine format from
   extension via `DocumentFormat::from_path`, call `check_document`, convert
   diagnostics to `RuntimeError::InvalidModel`.
3. **Issue Tracker example**: add computed fields `display` and `assignee_label` to
   `examples/issue-tracker/dadl.yaml` and equivalent `.json`; verify CLI tests.
4. **Tests**:
   - runtime library tests with `InMemoryStorage` + `tower::ServiceExt::oneshot`:
     health/model; CRUD lifecycle; computed chain/nested refs; null reference fallback;
     query filters/sort/pagination; computed write/query rejects; JSON decimal/extra
     round-trip; error status mapping; schema identical restart skip; invalid model
     startup failure.
   - PostgreSQL integration test (env-gated `DADL_TEST_DATABASE_URL`): start runtime
     against unique app id with Issue Tracker model, preload via HTTP CRUD, verify
     computed fields, query, restart with same model skips migration, restart with
     modified model (added computed/optional field) bumps revision and serves upgraded
     model.
5. **Docs**: `docs/runtime.md` (API reference, bodies, statuses, computed evaluation,
   schema revision, binary usage, Issue Tracker commands); README link/run command;
   `docs/data-engine.md` §8/§9 status updates.

## Affected files and modules

- `Cargo.toml`: add `dadl-runtime` member and workspace deps `axum`, tokio
  rt-multi-thread/net/macros, `tower` dev util.
- `crates/dadl-runtime/Cargo.toml`,
  `src/{lib,error,runtime,computed,json,api,main}.rs`,
  `tests/runtime_api.rs`, `tests/postgres_runtime.rs`.
- `examples/issue-tracker/dadl.yaml`, `examples/issue-tracker/dadl.json`.
- `docs/runtime.md`, `README.md`, `docs/data-engine.md`.
- `crates/dadl-cli/tests/cli.rs` if example assertions need updates (should remain
  passing with computed fields).

## Documentation impact

- `docs/runtime.md` (new): runtime setup, binary flags, schema revision behavior,
  endpoint reference, request/response JSON, computed evaluation/fallback, error table,
  Issue Tracker walkthrough.
- `README.md`: runtime docs link and `cargo run -p dadl-runtime` usage.
- `docs/data-engine.md`: attach runtime computed evaluation status; materialization/
  filter pushdown still deferred.

## Decisions and alternatives

- **axum + tokio** -> lightweight async HTTP matching existing async StoragePort/
  tokio-postgres stack; alternative hyper manual rejected.
- **`Box<dyn StoragePort>` behind Mutex** -> one runtime abstraction works with memory
  and PostgreSQL; avoids generic handler type explosion; mutex serialization acceptable
  for vertical slice.
- **Managed schema revision bump** -> existing planner/adapters key model versions by
  `ApplicationModel.version`; runtime normalizes content comparison and bumps revision
  to keep `_dadl.model_versions` unique without DB schema changes.
- **Recursive reference resolution with null-object fallback** -> lets expressions use
  nested reference paths and `coalesce` safely without joins/query engine.
- **Response separates `fields` and `computed`** -> preserves stored-only Data Engine
  record boundary while exposing evaluated computed values.

## Compatibility, risks, and rollback

- **Risk: recursive reference cycles/performance** -> depth limit 8 + visited path
  guard + null-object fallback; tests cover null/missing/self refs.
- **Risk: decimal precision loss** -> decimal values serialize as JSON strings, parse
  from strings/numbers into canonical strings, storage validates.
- **Risk: schema version confusion** -> content comparison normalizes version; initial
  apply uses parsed model version; subsequent bumps active+1; tests cover restart and
  upgrade.
- **Risk: breaking existing CLI issue-tracker tests** -> update YAML/JSON together and
  run workspace tests; computed fields additive to model output.
- **Rollback:** remove runtime crate/docs/example computed fields; data/computed specs
  unchanged.

## Open assumptions

- References `clarify.md`: auth/CORS/TLS, pooling, computed query pushdown/
  materialization, UI remain follow-ups.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`
- `cargo test -p dadl-runtime`
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
