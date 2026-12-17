# Tasks

## 1. Implementation

- [x] 1.1 Add `crates/dadl-runtime` workspace member/dependencies (`axum`, tokio runtime features, clap, tower dev) and implement `error.rs` (`RuntimeError`, `ApiError` DataError status/code mapping); verification: `cargo check -p dadl-runtime` succeeds.
- [x] 1.2 Implement model loader and `Runtime::new` schema bootstrap: analyze YAML/JSON, normalize version for comparison, skip identical active model, bump revision and apply planner plan with backfill/destructive options; verification: startup tests cover initial/identical/invalid/failure.
- [x] 1.3 Implement `computed.rs`: entity TypeEnvironment/graph, recursive reference resolution with depth/cycle null fallback, computed evaluation for record responses, DataValue/ExprValue conversions; verification: computed chain/nested/null tests pass.
- [x] 1.4 Implement `json.rs`: record serialization `{id,version,extra,fields,computed}`, typed field parsing (decimal string/number etc), query body parsing/filter ops, error JSON; verification: unit/API tests cover mapping and invalid queries.
- [x] 1.5 Implement `api.rs` axum router with `/health`, `/api/model`, CRUD/list/query/delete routes, transactional mutation wrapper; verification: in-memory API tests pass.
- [x] 1.6 Implement `main.rs` binary flags and Postgres startup; verification: binary builds and doc/flag behavior covered by tests or compile.
- [x] 1.7 Extend `examples/issue-tracker` YAML/JSON with computed fields `display`/`assignee_label`; add in-memory and PostgreSQL vertical slice tests including restart idempotence/upgrade; verification: runtime tests pass, CLI example tests still pass.

## 2. Documentation

- [x] 2.1 Create `docs/runtime.md` and add README link/usage; verification: docs match endpoints/bodies/statuses/binary flags.
- [x] 2.2 Update `docs/data-engine.md` §8/§9 for runtime computed evaluation/API status; verification: doc reflects implemented runtime and deferred materialization/pushdown.

## 3. Verification

- [x] 3.1 Run quality gate: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with `DADL_TEST_DATABASE_URL`; verification: all exit `0`.
- [x] 3.2 Run CLI checks for `examples/issue-tracker` YAML/JSON and runtime crate tests; verification: outputs match and `cargo test -p dadl-runtime` passes.
- [x] 3.3 Run SDD checks: `node scripts/check-change-size.mjs`, `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`, `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, and `node scripts/sdd-state.mjs check` after writing `verify.md`; verification: all exit `0`.
