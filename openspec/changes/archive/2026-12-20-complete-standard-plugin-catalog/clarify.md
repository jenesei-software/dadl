# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Capabilities** -> decision: add `providers: Vec<String>` to PluginCapabilities with skip_serializing_if empty; manifest builder `with_providers`; CLI plugin summary prints providers; JSON manifests include providers naturally.
- **Manifests** -> decision: add storage_memory (`@dadl/plugin-storage-memory`, provider `storage:memory`), storage_postgres (`@dadl/plugin-storage-postgres`, `storage:postgres`, requires data-core), runtime_http (`@dadl/plugin-runtime-http`, `runtime:http`, requires data-core), web_runtime (`@dadl/plugin-web-runtime`, `web-runtime:spa`, requires views); preset-app includes data-core, permissions, workflows, views, storage-memory, storage-postgres, runtime-http, web-runtime; register all (manifest-only okay).
- **Model metadata** -> decision: ApplicationModel fields `plugins: Vec<String>` serde default skip empty and `plugin_lock: Option<String>` serde default skip none; analyzer sets after resolve; update all ApplicationModel literals (script + compiler fixes); tests asserting canonical strings updated if plugin-containing.
- **Adapter** -> decision: StoragePort method `fn provider_ids(&self) -> &'static [&'static str] { &[] }`; InMemoryStorage `&["storage:memory"]`, PostgresStorage `&["storage:postgres"]`; wrappers default empty.
- **Runtime gate** -> decision: required ids computed from model: non-empty entities -> data-core; permissions Some -> permissions; workflows non-empty -> workflows; views Some -> views + web-runtime; if any feature (entities/permissions/workflows/views) also require runtime-http and map adapter providers to plugin ids (`storage:memory`->storage-memory, `storage:postgres`->storage-postgres; unknown provider -> Config error). Missing required plugin -> RuntimeError::Config naming plugin. Bare envelope with no feature sections not gated.
- **Tests/docs** -> decision: standard plugin tests update manifest ids/preset order/providers; analyzer test asserts model.plugins/lock; runtime_api test rejects data-core-only model and accepts preset-app; docs/plugins.md/roadmap update.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Physical crate split of runtime/storage implementations into plugin crates | Code layout vs gating | Static in-repo plugin tier: manifests + capability gating completed; physical file move optional future refactor | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
