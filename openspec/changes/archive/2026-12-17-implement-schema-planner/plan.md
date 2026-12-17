# Plan

## Approach

1. **Extend `dadl-data` schema DTOs** (`schema.rs`):
   - add `SchemaChangeKind::RenameEntity { from, to }`, `RenameField { entity, from, to }`,
     `AlterField { entity, field, change: FieldChange }`;
   - add `FieldChange` enum (`Type`, `Required`, `Unique`, `Values`, `Target`,
     `Default`);
   - re-export from `lib.rs`.
2. **Implement `schema_planner.rs`** in `dadl-data`:
   - `SchemaPlanner::plan(current: Option<&ApplicationModel>, target: &ApplicationModel) -> SchemaPlan`;
   - index entities/fields by stable id; emit entity renames, retained-entity field
     changes (rename, add field with additive/backfill class, drop field, alter fields
     with classification), entity drops, entity creates in deterministic order;
   - safe type conversion matrix and metadata classification per spec;
   - deterministic BTreeMap iteration and existing `SchemaPlan::new` hash.
3. **Update `InMemoryStorage`** (`memory.rs`):
   - `class_matches_change` accepts rename/additive AlterField rules;
   - apply `RenameEntity` (move table map key), `RenameField` (rename record field keys),
     additive `AlterField` (no record rewrite; target model update), destructive
     `AlterField(Type)` (reset values to default/null);
   - preserve backfill rejection.
4. **Update `PostgresStorage`** (`storage.rs`):
   - `class_matches_change` for new kinds;
   - apply `RenameEntity`/`RenameField` DDL;
   - additive `AlterField` DDL: `ALTER COLUMN SET DEFAULT`/`DROP DEFAULT` and
     `DROP NOT NULL`;
   - destructive `AlterField(Type)` under opt-in: drop old column + add new mapped
     column (and re-add FK if reference), existing rows get default/null;
   - keep `_dadl.schema_objects` upsert behavior updating physical_name for same
     logical id and marking dropped objects.
5. **Tests**:
   - `dadl-data` unit tests for planner classification/order/hash;
   - `dadl-data` conformance tests for memory rename/additive AlterField/destructive
     AlterField/backfill rejection;
   - `dadl-data-postgres` integration test for planner-generated rename + additive
     AlterField on real PostgreSQL including rows preserved, DDL updated, and
     `_dadl.schema_objects` mapping stable id -> new physical name.
6. **Documentation**:
   - `docs/data-engine.md` §7/§9: planner implementation status, type matrix, ordering,
     remaining backfill executor/planner follow-ups.

## Affected files and modules

- `crates/dadl-data/src/schema.rs`, `schema_planner.rs` (new), `lib.rs`, `memory.rs`.
- `crates/dadl-data/tests/port_conformance.rs` (or new planner tests).
- `crates/dadl-data-postgres/src/storage.rs`, `crates/dadl-data-postgres/src/ddl.rs`
  if new DDL helpers are needed.
- `crates/dadl-data-postgres/tests/postgres_conformance.rs`.
- `docs/data-engine.md`.

## Documentation impact

- `docs/data-engine.md`: update §7 with planner behavior/type matrix and §9 status
  (automatic planner implemented; backfill executor still follow-up).

## Decisions and alternatives

- **Pure synchronous planner in `dadl-data`** -> no I/O/driver dependency; adapters
  consume resulting `SchemaPlan`.
- **Match by stable id, rename as explicit change kind** -> preserves data without
  drop/add while name-only changes remain destructive.
- **Single `AlterField` with typed `FieldChange`** -> makes classification auditable
  and lets adapters implement only additive/destructive classes they advertise.
- **Destructive type change as column replacement** -> explicit opt-in data-loss
  semantics without pretending to provide lossless conversion.
- **Backfill remains unsupported** -> preserves explicit transformation boundary.

## Compatibility, risks, and rollback

- **Risk: existing plans/adapters break due new enum variants** -> update both
  in-memory and PostgreSQL exhaustive matches; run full workspace tests.
- **Risk: rename ordering mistakes** -> fixed order (entity renames first, field
  changes using target entity names, drops, creates) and tests with entity+field
  renames together.
- **Risk: PostgreSQL column replacement loses constraints** -> re-add full column
  definition and deferred FK; tests inspect schema behavior.
- **Rollback:** revert planner module/DTO extensions/adapter changes/docs; old plans
  remain valid.

## Open assumptions

- References `clarify.md`: backfill transformation execution and production
  pooling/TLS remain follow-ups.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`
- `cargo test -p dadl-data` planner/conformance tests
- `cargo test -p dadl-data-postgres` against local PostgreSQL
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
