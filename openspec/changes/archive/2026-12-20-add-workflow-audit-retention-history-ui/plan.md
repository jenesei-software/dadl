# Plan

## Approach

1. Extend storage port/adapter with audit pruning (memory + PostgreSQL) and tests.
2. Add SecurityOptions/CLI retention option and transactional startup prune.
3. Add web runtime history API methods/types and CardPage History/Export CSV panel;
   extend FakeApi/tests.
4. Update docs/runtime.md, docs/web-runtime.md, docs/roadmap.md.

## Affected files

- `crates/dadl-data/src/{port,memory}.rs`, `crates/dadl-data-postgres/src/storage.rs`
- `crates/dadl-runtime/src/{security,runtime,main}.rs`, `crates/dadl-cli/src/main.rs`
- tests in dadl-data/dadl-data-postgres/dadl-runtime
- `apps/web-runtime/src/{api,model,CardPage,App.test}.tsx|ts`, `styles.css`
- docs/runtime.md, docs/web-runtime.md, docs/roadmap.md

## Documentation impact

- `docs/runtime.md`: audit retention CLI/env/startup pruning.
- `docs/web-runtime.md`: card History panel and CSV export.
- `docs/roadmap.md`: R-03 retention/export/history UI done.

## Decisions and alternatives

- Add default trait method so custom/test adapters keep compiling; real adapters
  implement it. Startup prune is simple and deterministic; scheduling can be external.
- CSV download uses Blob + anchor with authenticated fetch to preserve bearer/actor
  headers (plain links cannot send headers).

## Compatibility, risks, rollback

- Additive config/method/UI; default retention unset leaves behavior unchanged.
- Rollback: remove prune method/option/UI/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm web-runtime/website tests and builds
- OpenSpec/SDD checks after verify.md
