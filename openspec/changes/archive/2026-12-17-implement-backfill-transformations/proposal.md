## Goal

Implement explicit backfill transformations so schema plans classified as `Backfill`
can be reviewed and applied safely by the in-memory and PostgreSQL adapters instead of
being rejected as `UnsupportedCapability`: safe type conversions, null filling
(default or explicit value), unique constraint validation, enum check rebuilds, and
reference target replacement.

## Context

`SchemaPlanner` classifies changes into `Additive`, `Backfill`, and `Destructive`,
but adapters currently advertise only Additive/Destructive and reject any plan
containing `Backfill` with `UnsupportedCapability`. `docs/data-engine.md` §7 requires
backfill changes to name their data transformation and result and run as explicit
steps.

This change adds a `BackfillTransformation` descriptor to `SchemaChange`, lets callers
supply explicit fill values via `SchemaPlanner::plan_with_backfills`, and implements
backfill execution in both adapters with safe validation/error mapping and atomic
migration semantics.

## In scope / out of scope

### In scope

- `dadl-data` schema DTOs:
  - `BackfillTransformation` enum: `Convert { from, to }`, `FillNulls`, `FillWith(DataValue)`,
    `Validate`, `RebuildConstraint`;
  - `SchemaChange.transformation: Option<BackfillTransformation>` included in plan hash;
  - `SchemaPlanner::plan_with_backfills(current, target, &BTreeMap<String, DataValue>)`
    (key `"entity.field"`); `plan` remains empty backfill map.
- Planner attaches transformations:
  - safe `AlterField(Type)` -> `Convert`;
  - `AddField` required without default -> `FillWith(value)` when supplied else `FillNulls`;
  - `Required false->true` -> `FillNulls`;
  - `Unique` -> `Validate`;
  - `Values`/`Target` -> `RebuildConstraint`.
- Adapter capabilities include `Backfill`.
- Memory adapter executes backfills:
  - safe value conversions (`string/email/text/enum` family, `integer->decimal`,
    `date->datetime` midnight UTC), enum value validation;
  - `AddField`/required fill from explicit value or target default/null validation;
  - unique validation (duplicate -> `ConstraintViolation(Unique)`);
  - enum values revalidation (`Check`) and reference target revalidation (`ForeignKey`).
- PostgreSQL adapter executes backfills with real SQL/DDL in the migration transaction:
  - `AddField` backfill: add nullable column, fill with explicit value/default, then
    `SET NOT NULL` if required;
  - safe type conversion via `ALTER COLUMN TYPE ... USING ...`, default/check rebuild;
  - required fill nulls + `SET NOT NULL`; unique add/drop constraint; enum check
    constraint rebuild; reference FK replacement;
  - errors map to stable `DataError` and leave active version/state unchanged with
    failed migration history.
- Update existing tests that asserted backfill unsupported to assert new behavior;
  add backfill tests for memory and PostgreSQL.
- Documentation update in `docs/data-engine.md` §7/§9.

### Out of scope

- Arbitrary expression/script backfill transformations or user-defined SQL transforms
  (only typed Convert/Fill/Validate/RebuildConstraint transformations).
- Cross-table data migration jobs/background workers.
- Computed-field evaluation/materialization, permissions, workflows, HTTP API, UI.
- Connection pooling/TLS and other production PostgreSQL hardening.

## Acceptance criteria

- [ ] `SchemaChange` carries optional `BackfillTransformation` included in deterministic plan hash; `SchemaPlanner::plan_with_backfills` attaches transformations per rules; `plan` remains compatible with empty backfill map.
- [ ] Both adapters advertise `Backfill` in `schema_change_classes`.
- [ ] Memory adapter applies safe type conversions, FillWith/FillNulls required/AddField, unique/enum/reference validations with stable errors; failed apply leaves previous state/model unchanged.
- [ ] PostgreSQL adapter executes all backfill transformation categories in transactional DDL/DML, preserves data, records applied history, and on failure rolls back with failed migration/history and previous active version.
- [ ] Existing tests expecting `UnsupportedCapability` for Backfill are updated; new memory and PostgreSQL tests cover success and failure paths.
- [ ] Existing workspace tests remain green; fmt/clippy/SDD checks pass.
- [ ] `docs/data-engine.md` reflects implemented backfill transformations and remaining follow-ups.

## Capabilities

### New Capabilities

- `dadl-backfill-transformations`: SchemaChange transformation metadata, planner
  `plan_with_backfills`, and transformation execution semantics across adapters.

### Modified Capabilities

- `dadl-data-memory-adapter`: Capabilities include Backfill; schema application executes
  backfill transformations instead of rejecting them.
- `dadl-data-postgres-adapter`: Capabilities include Backfill.
- `dadl-data-postgres-schema`: Safe schema-plan application executes backfill
  transformations (fill, convert, constraint rebuild) atomically.

## Assumptions

- Explicit fill values are supplied by callers as `DataValue` keyed by
  `"<entity>.<field>"`; without a value `AddField` required/no-default uses `FillNulls`
  and fails if existing rows remain null.
- Backfill validation failures use existing stable `ConstraintViolation` kinds
  (`NotNull`, `Unique`, `Check`, `ForeignKey`) or `SchemaConflict` for unsupported
  conversions; failed migrations do not advance active model version.
- Reference target changes rebuild FK constraints only; cross-table key rewrites are
  out of scope.
