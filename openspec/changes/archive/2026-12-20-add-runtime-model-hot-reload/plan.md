# Plan

## Approach

1. Refactor RuntimeInner model/computed to RwLock<Arc> snapshots; store reload options
   and add reload_model.
2. Add watcher task and RuntimeOptions fields; CLI runtime/dev flags.
3. Add reload and watcher tests; docs/roadmap.

## Affected files

- `crates/dadl-runtime/src/{runtime,api,access,policy,computed,json}.rs`
- `crates/dadl-runtime/tests/runtime_api.rs`
- `crates/dadl-runtime/src/main.rs`
- `crates/dadl-cli/src/main.rs`
- `docs/runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/runtime.md`: `--watch-model`/interval flags, reload semantics/limitations.
- `docs/roadmap.md`: X-02 complete.

## Decisions and alternatives

- Polling file content with weak tokio task avoids notify dependency and test flakiness;
  snapshot Arc model/computed gives lock-free reads per request after a short RwLock
  clone.
- Reuse startup schema sync path for reload so migrations/history/version semantics
  stay consistent.

## Compatibility, risks, rollback

- Additive options/CLI/method; `model()` now returns Arc snapshot (callers deref same).
- Risk: reload with destructive schema fails unless configured; previous model stays.
- Rollback: remove fields/watcher/reload/Arc refactor/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm tests/build
- OpenSpec/SDD checks after verify.md
