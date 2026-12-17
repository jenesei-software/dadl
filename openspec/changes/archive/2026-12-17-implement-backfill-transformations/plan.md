# Plan

## Approach

1. **`dadl-data` schema DTOs**:
   - add `BackfillTransformation` enum and `SchemaChange.transformation:
     Option<BackfillTransformation>`; `SchemaChange::new` sets None, add
     `with_transformation`/`backfill` constructor; include transformation in plan hash;
   - `SchemaPlanner::plan_with_backfills` builds changes then attaches transformations
     (AddField FillWith/FillNulls lookup; Type Convert; Required FillNulls; Unique
     Validate; Values/Target RebuildConstraint); `plan` delegates with empty map.
   - Re-export `BackfillTransformation`.
2. **Memory adapter** (`memory.rs`):
   - include Backfill in capabilities; remove early backfill rejection; update
     `class_matches_change` to accept Backfill AddField/AlterField matching rules;
   - implement AddField backfill (fill existing records with FillWith value or default;
     validate required/type/enum), AlterField Backfill:
     * Type Convert safe conversion + validation/default? value conversion;
     * Required FillNulls with target default;
     * Unique Validate duplicate check when to=true;
     * Values validate enum values against target;
     * Target validate UUID references in target table;
   - validation error returns ConstraintViolation; apply already operates on cloned
     state so committed state unchanged on error.
3. **PostgreSQL adapter** (`storage.rs`, `ddl.rs`):
   - capabilities include Backfill; remove backfill rejection; class match updates;
   - AddField Backfill: nullable column add via field copy `required=false`, fill via
     param (FillWith) or default literal (FillNulls + target default), then `SET NOT
     NULL` if target required;
   - AlterField Backfill:
     * Type: drop default and check constraints on column, `ALTER TYPE new_type USING
       col::text::new_type`, restore target default and enum CHECK if target enum;
     * Required false->true: fill nulls using target default then SET NOT NULL;
     * Unique: add unique constraint (to=true) or drop existing unique constraint
       (to=false) using pg_constraint lookup;
     * Values: drop existing check constraints on column and add new enum CHECK;
     * Target: drop existing FK constraint on column and add new FK via existing DDL
       helper;
   - helper functions for constraint lookup/drop/add, column default/check SQL.
4. **Tests**:
   - update existing tests asserting UnsupportedCapability for Backfill:
     memory capability test, PG capability test, memory `backfill_plan_unsupported`,
     memory planner test tail, PG `backfill_plan_unsupported` segment;
   - new memory tests for each transformation (safe conversion, FillWith/FillNulls,
     required fill, unique/enum/FK validations & failure atomicity);
   - new PostgreSQL test covering safe conversion, AddField fill+not-null,
     required fill, unique add/drop, enum check update, FK target replacement, success
     history/activation, and failure rollback/history.
5. **Docs**: `docs/data-engine.md` §7 backfill transformations implemented, capabilities
   include Backfill; §9 remaining follow-ups updated.

## Affected files and modules

- `crates/dadl-data/src/schema.rs`, `schema_planner.rs`, `lib.rs`, `memory.rs`.
- `crates/dadl-data/tests/port_conformance.rs`, `schema_planner.rs` (update/new).
- `crates/dadl-data-postgres/src/ddl.rs`, `storage.rs`, `tests/postgres_conformance.rs`.
- `docs/data-engine.md`.

## Documentation impact

- `docs/data-engine.md`: §7.1/§7.3 document `BackfillTransformation`/`plan_with_backfills`
  and executable backfill categories; §9 status lists backfill implemented and
  remaining follow-ups.

## Decisions and alternatives

- **Explicit transformation descriptor on `SchemaChange`** -> auditable plans and hash
  integrity; adapters can branch deterministically instead of inferring transformations.
- **Optional explicit fill map in planner** -> supports required-fields without default
  while preserving existing `SchemaPlanner::plan` API; FillNulls still validates/fails
  when data can't be filled.
- **Transactional PG DDL/DML with rollback** -> no partial column/constraint changes;
  existing failed-migration recording semantics preserved.
- **Memory cloning state** -> atomic backfill failure naturally.

## Compatibility, risks, and rollback

- **Risk: existing tests expect Backfill rejection** -> systematically update and add
  new backfill success/failure tests.
- **Risk: PG constraint lookup/drop naming** -> query `pg_constraint` joined to
  `pg_attribute` by schema/table/column and type (`c`/`u`/`f`) instead of assuming
  default names; re-add constraints with explicit types.
- **Risk: type cast failures** -> rely on PostgreSQL cast errors mapped to
  `ConstraintViolation(Check)`/`SchemaConflict`; failure rolls back schema transaction.
- **Rollback:** revert DTO/planner/adapter backfill support/docs; Backfill plans return
  to `UnsupportedCapability`.

## Open assumptions

- References `clarify.md`: arbitrary expression/script backfills and computed
  evaluation/materialization remain follow-ups.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`
- `cargo test -p dadl-data` / `cargo test -p dadl-data-postgres`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
