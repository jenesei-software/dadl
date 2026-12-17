# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Planner API** -> decision: pure synchronous `SchemaPlanner::plan(current: Option<&ApplicationModel>, target: &ApplicationModel) -> SchemaPlan` in `dadl-data`; re-exported publicly.
- **Identity matching** -> decision: entities and fields matched by `EntityModel.id`/`FieldModel.id`; names are physical names; stable-id rename emits `RenameEntity`/`RenameField` Additive; name-only id change is drop+create.
- **Plan ordering** -> decision: entity renames, then retained-entity field changes, then entity drops, then new entity creates, each group sorted deterministically by stable id/name; plan hash from existing `SchemaPlan::new`.
- **Field change DTO** -> decision: `SchemaChangeKind::AlterField { entity, field, change: FieldChange }` with `FieldChange` variants `Type`, `Required`, `Unique`, `Values`, `Target`, `Default`.
- **Type conversion matrix** -> decision: safe (`string`/`email`/`text`/`enum` family, `integer -> decimal`, `date -> datetime`) = `Backfill`; all other type changes = `Destructive`.
- **Metadata classification** -> decision: `required true->false` and `default` changes `Additive`; `required false->true`, `unique`, `values`, `target` changes `Backfill`.
- **Destructive AlterField Type execution** -> decision: adapters execute as drop+add column replacement only with `allow_destructive`; existing values reset to new default or null; without opt-in `MigrationRequired`.
- **Additive AlterField execution** -> decision: memory adapter updates schema behavior via target model with existing records unchanged; PostgreSQL executes `ALTER COLUMN SET/DROP DEFAULT` and `DROP NOT NULL`.
- **Backfill execution** -> decision: remains `UnsupportedCapability`; planner only classifies backfill for review.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Backfill transformation executor | Applying safe type changes/required/unique/enum backfills | Deferred follow-up; planner emits classified Backfill plans | architect |
| Pooling/reconnect/TLS | Production PostgreSQL | Deferred follow-up | architect |
| Computed fields/permissions | Later platform layers | Deferred separate changes | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
