# Plan

## Approach

1. Add `SchemaPlan::to_json`/shared serialization and runtime dev migration
   preview/apply handlers with backfill parsing, validation, apply/swap and tests.
2. Add Studio migration API types/client methods and MigrationPanel UI/CSS wired into
   App, with component tests.
3. Update docs/studio/devtools/runtime/roadmap; run full checks.

## Affected files

- `crates/dadl-data/src/schema.rs`
- `crates/dadl-cli/src/main.rs` (optional delegation to `SchemaPlan::to_json`)
- `crates/dadl-runtime/src/{dev.rs,runtime.rs,api.rs}`
- `crates/dadl-runtime/tests/dev_api.rs`
- `apps/studio/src/{model.ts,api.ts,MigrationPanel.tsx,App.tsx,styles.css,App.test.tsx}`
- `docs/{studio.md,devtools.md,runtime.md,roadmap.md}`

## Documentation impact

- `docs/studio.md`: migration panel features/dev endpoint rows/limitations.
- `docs/devtools.md`, `docs/runtime.md`: dev API migration endpoints and Studio UI
  status.
- `docs/roadmap.md`: D-05 interactive Studio UI complete.

## Decisions and alternatives

- Reuse runtime storage/model state (no new DB connection config) so Studio acts on
  the same local database/schema as the running runtime.
- Accept typed JSON backfills in dev API instead of CLI string syntax; UI validates
  JSON locally and requires fresh preview before apply.
- Explicit allow_destructive request flag keeps destructive migrations opt-in.

## Compatibility, risks, rollback

- Additive dev endpoints/panel/types; disabled dev API behavior unchanged; CLI/API
  plan JSON shape unchanged.
- Risk: apply swaps snapshots under storage lock; errors map through existing data
  errors and leave storage/model unchanged on failure.
- Rollback: remove endpoints/handlers/panel/types/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm studio test/build, web-runtime/website tests/build/parity
- OpenSpec strict validate, change-size, sdd-state
