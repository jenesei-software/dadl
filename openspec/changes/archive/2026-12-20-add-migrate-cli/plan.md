# Plan

## Approach

1. Add `Migrate` command to CLI and `run_migrate` async implementation:
   - load model via `load_valid_model` (registry/plugin dirs aware);
   - connect PostgreSQL with shared `DatabaseOptionsArgs`;
   - compare active model; plan with backfills; preview or apply; render human/JSON.
2. Add backfill scalar parser and plan JSON renderer helpers.
3. Add PostgreSQL CLI integration test (`migrate_cli.rs`) covering dry-run/apply/backfill/no-op/destructive.
4. Update docs/devtools.md, docs/runtime.md, docs/roadmap.md.

## Affected files

- `crates/dadl-cli/src/main.rs`
- `crates/dadl-cli/tests/migrate_cli.rs` (new)
- `docs/devtools.md`, `docs/runtime.md`, `docs/roadmap.md`

## Documentation impact

- `docs/devtools.md`: `dadl migrate` usage/options/output/backfill syntax.
- `docs/runtime.md`: CLI migration command available alongside startup migration.
- `docs/roadmap.md`: D-05 done (CLI preview/apply; UI remains future).

## Decisions and alternatives

- Reuse `SchemaPlanner`/`PostgresStorage`/`DatabaseOptionsArgs`; no new storage logic.
- Dry-run performs no schema/migration writes.
- Backfill values scalar; full typed expression/backfill UI out of scope.

## Compatibility, risks, rollback

- Additive CLI command; runtime startup behavior unchanged.
- Risk: version bump logic must match runtime startup (active.version+1); implemented and tested.
- Rollback: remove command/test/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/website test` and build
- OpenSpec/SDD checks
