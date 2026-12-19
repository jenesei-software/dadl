# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **CLI shape** -> decision: add `Commands::Migrate { path: PathBuf, #[arg(long)] database_url: String, #[arg(long)] app_id: Option<String>, #[arg(long)] dry_run: bool, #[arg(long)] allow_destructive: bool, #[arg(long)] backfill: Vec<String>, #[arg(long, value_enum, default_value_t=OutputFormat::Human)] format: OutputFormat, #[command(flatten)] database_options: DatabaseOptionsArgs }`.
- **Semantics** -> decision: load valid model via registry (plugin_dirs aware); resolve database options; connect PostgresStorage; get schema_state; if active canonical_without_version == model canonical_without_version -> output `{valid:true, up_to_date:true, applied:false, dry_run, app_id, active_version, migrations}` human summary and exit 0. Else target = model clone with version = active.version+1 when active exists; parse backfills (`key=value`, split once; value: "true"/"false" bool, integer i64, quoted JSON string via serde_json, else bare string -> DataValue::String); plan = SchemaPlanner::plan_with_backfills(active.as_ref(), &target, &backfills). JSON plan fields: from_version, to_version, plan_hash, changes list with class `additive|backfill|destructive`, kind variant name+fields via helper JSON, transformation optional. Dry-run prints applied false, output and exit 0 without calling apply. Apply calls `apply_schema_plan(plan, ApplyOptions{allow_destructive})`; on error output valid false/error code/message exit 1; success outputs applied true + plan + migration fields.
- **Human output** -> decision: concise lines `Plan: app_id from -> to (hash)`, one line per change, `Dry run: no changes applied` or `Applied migration ...`.
- **Tests** -> decision: new `crates/dadl-cli/tests/migrate_cli.rs` using `DADL_TEST_DATABASE_URL` (skip if unset) and unique app id; model v1 simple entity; dry-run create -> applied false no migration? apply -> version1; v2 adds required field `status` with backfill `note.status=active` -> dry-run applied false assert backfill change; apply -> version2; repeat -> up_to_date true; destructive remove field without flag -> exit1, with flag succeeds. Test cleanup? database rows remain unique app; okay.
- **Docs** -> decision: add `dadl migrate` section in docs/devtools.md; update docs/runtime.md (CLI migration command now exists), docs/roadmap.md D-05 done.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Workflow Studio migration UI | Interactive UI | CLI preview/apply implemented; UI remains future | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
