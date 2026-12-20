# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Data API** -> decision: add `SchemaPlan::to_json()` in dadl-data returning `{from_version,to_version,plan_hash,changes:[{class,kind,entity,field?,detail?,transformation?}]}` matching CLI schema output; reuse in runtime dev (CLI may delegate too).
- **Backfills parsing** -> decision: dev JSON `backfills` must be object string keys containing `.`; values map Null/Bool/Integer/Decimal(number string)/String; invalid -> 400 INVALID_BODY.
- **Preview/apply semantics** -> decision: preview locks storage session, reads schema_state, invalid model returns valid:false diagnostics plan null; canonical-equal ignoring version -> up_to_date true; else target model version active+1 (or source version if no active), plan_with_backfills. Apply checks model.application.id == runtime model application id else 400 MIGRATION_APP_MISMATCH; enforces required plugins like startup (Config/Error mapped 400? return ApiError::bad_request MIGRATION_PLUGIN_MISSING or from_runtime); applies `ApplyOptions{allow_destructive}`, swaps model/computed snapshots; returns migration `{from_version,to_version,plan_hash,status,message}`. Errors mapped via ApiError::from_data_error; destructive blocked stays structured error without mutation.
- **Studio panel** -> decision: new MigrationPanel.tsx mounted in App side; props api/source(snapshot)/format/modelValid. Backfill textarea default `{}`; parse JSON object, invalid local `INVALID_BACKFILLS: ...`; previewKey tracks source/format/backfillText so edits require re-preview; allowDestructive checkbox; Apply disabled if loading, key mismatch, !preview.valid, up_to_date, or destructive present && !allowDestructive; show plan changes, destructive warning, applied status, migration record, structured errors.
- **Tests/docs** -> decision: dev_api tests with small runtime model (preview/apply backfill/destructive/noop/app mismatch/invalid); Studio App.test fake handlers + preview/apply/local invalid JSON tests; update docs/studio.md, docs/devtools.md, docs/runtime.md, docs/roadmap.md D-05 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Browser connection config for arbitrary DB URLs | Remote migration targeting | Studio migrates runtime-configured app schema only; CLI covers other DB targets | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
