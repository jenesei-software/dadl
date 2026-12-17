# Plan

## Approach

1. **Model (`crates/dadl-model/src/lib.rs`)** — add `computed: Option<String>` to
   `FieldModel` with serde skip/default and `is_computed()` helper; `FieldModel::new`
   initializes `None`.
2. **Analyzer (`crates/dadl-analyzer`)** — add `dadl-expressions` and
   `dadl-dependencies` dependencies:
   - allow `computed` on fields; computed branch validates only `id`/`type`/`computed`,
     rejects other properties and enum/reference types with `DADL_INVALID_COMPUTED_FIELD`;
   - store expression string in `FieldModel.computed`;
   - after normalization, per-entity computed validation:
     - build entity-scoped `TypeEnvironment` (same-entity fields as root vars; reference
       object types recursively with visited-entity guard);
     - compile each computed expression via `ExpressionEngine::compile`; verify result
       type equals declared field type; diagnostics `DADL_INVALID_EXPRESSION` at
       `entities.<e>.fields.<f>.computed`;
     - build `DependencyGraph` from compiled computed expressions; report
       `DADL_DEPENDENCY_CYCLE` at entity path with cycle path.
3. **Schema planner (`crates/dadl-data/src/schema_planner.rs`)** — filter computed
   fields from current/target stored-field indexes, target field planning, and dropped
   field planning; stored<->computed transitions become drop/add physical changes;
   computed-only differences ignored.
4. **Adapters**:
   - `ddl.rs` `create_table_sql` skips computed fields; `storage.rs`
     `upsert_schema_objects` skips computed fields; AddField/AlterField/RenameField on
     computed fields rejected defensively;
   - memory `memory.rs` and PostgreSQL `storage.rs`/`sql.rs`: CRUD insert/update/
     validation/defaults/unique/FK/select/row decode skip computed fields and reject
     writes to computed fields; query validation rejects computed fields in filter/sort
     with `InvalidQuery`; PG `select_columns`/`row_to_record` skip computed fields.
5. **Examples/Cli** — add `examples/computed-fields/dadl.yaml` + `.json`; CLI test for
   check/print-model.
6. **Docs** — `docs/language.md` computed fields section, `docs/diagnostics.md` new
   codes, `docs/data-engine.md` §8 policy/status.
7. **Tests** — analyzer tests (valid/nested/cycles/invalid syntax/type mismatch/
   disallowed constraints/type/YAML-JSON), planner+memory tests (no physical column,
   CRUD ignores, query rejects, stored->computed drop), PostgreSQL integration test
   (no column, insert/query stored, computed filter/sort rejected).

## Affected files and modules

- `Cargo.toml`: analyzer workspace deps (`dadl-expressions`, `dadl-dependencies`).
- `crates/dadl-model/src/lib.rs`.
- `crates/dadl-analyzer/Cargo.toml`, `src/lib.rs`.
- `crates/dadl-data/src/schema_planner.rs`, `src/memory.rs`, `src/memory.rs`/tests.
- `crates/dadl-data-postgres/src/ddl.rs`, `src/sql.rs`, `src/storage.rs`, tests.
- `examples/computed-fields/dadl.yaml`, `dadl.json`.
- `crates/dadl-cli/tests/cli.rs`.
- `docs/language.md`, `docs/diagnostics.md`, `docs/data-engine.md`.

## Documentation impact

- `docs/language.md`: computed field syntax/type rules/expression env/storage policy.
- `docs/diagnostics.md`: add `DADL_INVALID_COMPUTED_FIELD`, `DADL_INVALID_EXPRESSION`,
  `DADL_DEPENDENCY_CYCLE`.
- `docs/data-engine.md`: §8 policy now includes computed syntax/analyzer validation;
  evaluation/materialization still follow-ups; §9 status.

## Decisions and alternatives

- **Explicit `type` on computed fields** -> avoids type-inference ordering issues,
  lets all computed types be available in the entity environment before compilation.
- **Root variables = same-entity fields** -> matches natural expressions like
  `price * quantity`; nested reference paths still type-check through Object types.
- **One DependencyGraph per entity** -> catches cycles via existing engine; cross-entity
  paths remain external inputs in this slice.
- **Computed field virtual in planner/adapters** -> enforces v1 policy; stored/computed
  transitions become explicit drop/add.

## Compatibility, risks, and rollback

- **Risk: stored-field loops accidentally include computed fields** -> audit planner,
  DDL, CRUD validation, query validation, select/row decode, schema_objects loops;
  tests cover memory and PostgreSQL.
- **Risk: reference type recursion in analyzer** -> visited-entity guard returns empty
  Object on cycle; nested valid paths work.
- **Risk: model JSON changes break existing tests** -> `computed` skipped when None;
  existing canonical model output unchanged.
- **Rollback:** remove computed property support/analyzer validation/policy filters and
  docs/example; existing documents behave as before.

## Open assumptions

- References `clarify.md`: record-level computed evaluation, cross-entity dependencies,
  and materialization are deferred.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` (with `DADL_TEST_DATABASE_URL`)
- `cargo run -p dadl-cli -- check examples/computed-fields/dadl.yaml` and `.json`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
