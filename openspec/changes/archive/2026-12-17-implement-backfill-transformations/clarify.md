# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Transformation DTO** -> decision: `SchemaChange.transformation: Option<BackfillTransformation>`; variants `Convert{from,to}`, `FillNulls`, `FillWith(DataValue)`, `Validate`, `RebuildConstraint`; included in plan hash.
- **Explicit fill values** -> decision: `SchemaPlanner::plan_with_backfills(current, target, &BTreeMap<String, DataValue>)` keyed by `"<entity>.<field>"`; `plan` uses empty map. Required AddField without default uses FillWith when provided else FillNulls (fails only if rows remain null).
- **Planner transformations** -> decision: safe Type -> Convert; Required false->true -> FillNulls; Unique -> Validate; Values/Target -> RebuildConstraint; AddField per above.
- **Capabilities** -> decision: both adapters now advertise Additive, Backfill, Destructive; remove Backfill early rejection.
- **Memory conversions** -> decision: text-family/enum strings unchanged with target enum validation; Integer -> Decimal via decimal string; Date -> DateTime `${date}T00:00:00Z`; failing validation returns ConstraintViolation (NotNull/Unique/Check/ForeignKey) and apply stays atomic on cloned state.
- **PostgreSQL execution** -> decision: all backfill DDL/DML runs in the schema transaction; AddField backfill adds nullable column, updates values, then SET NOT NULL; Type converts via `USING col::text::newtype` with default/check rebuild; Required fills nulls then SET NOT NULL; Unique adds/drops constraint; Values drops/creates check; Target drops/creates FK; failures roll back and record failed migration.
- **Error mapping** -> decision: data/constraint failures map to existing ConstraintViolation kinds; unsupported transformation/state conflicts use SchemaConflict; failed migration history/previous active version preserved.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Arbitrary expression/script data migration transforms | Custom bulk rewrites | Deferred; only typed Convert/Fill/Validate/RebuildConstraint | architect |
| Computed field evaluation/materialization | Runtime reads | Deferred follow-up | architect |
| Pooling/TLS/permissions/workflows/UI | Production/runtime layers | Deferred follow-ups | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
