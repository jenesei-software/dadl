# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **State swap** -> decision: RuntimeInner model/computed become StdRwLock<Arc<...>>; Runtime::model()->Arc<ApplicationModel>, Runtime::computed_runtimes()->Arc<BTreeMap<String,EntityComputed>>; handlers use snapshots/coercions; RuntimeInner stores allow_destructive/backfills for reload.
- **Reload** -> decision: `reload_model(&self, model)` lock base storage mutex directly, schema_state, compare canonical_without_version; if same return Ok(false); bump target.version=active+1; SchemaPlanner::plan_with_backfills(active,target,backfills), apply allow_destructive; build_computed_runtimes; swap RwLock states; return Ok(true). Errors propagate without swap.
- **Watcher** -> decision: RuntimeOptions add model_watch_path Option<PathBuf>, model_watch_interval_seconds u64 (0 default disables for library); after runtime construct spawn weak-ref tokio interval task if path Some and interval>0; initial source read; each tick read file; if content changed parse DocumentFormat::from_path + load_model_str; valid => reload_model, invalid ignore; task stops on weak upgrade fail.
- **CLI** -> decision: dadl-runtime Args add --watch-model bool env DADL_WATCH_MODEL, --watch-model-interval-seconds u64 env DADL_WATCH_MODEL_INTERVAL_SECONDS default 1; set path args.model when watch; dadl dev add --watch bool passed through run_dev/run_dev_server to RuntimeOptions watch path model_path interval 1.
- **Tests/docs** -> decision: runtime_api test reload_model computed expression update + invalid reload retains; watcher temp file test interval 1 polls /api/model + computed; docs/runtime.md flags/reload section; docs/roadmap.md X-02 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| External plugin dirs in watcher | Custom sections | Watcher uses standard registry; restart required for plugin-dir packages | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
