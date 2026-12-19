# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Crate layout** -> decision: new `crates/dadl-standard-plugins` crate depends only on `dadl-kernel`; modules `data_core`, `permissions`, `workflows`, `views`, `presets` expose `manifest()`/constants and `standard_manifests()`/`standard_registry()`. Standard plugin ids/versions/sections/includes/requires stay unchanged so preset lock hash stays identical.
- **Kernel cleanup** -> decision: remove `PluginRegistry::standard()` and all standard manifest literals from `dadl-kernel`; kernel tests build a local custom registry with equivalent manifests for resolution mechanics. `PluginRegistry::new()` remains empty default.
- **Consumers** -> decision: `dadl-analyzer` and `dadl-cli` add `dadl-standard-plugins` dependency and replace `PluginRegistry::standard()` with `dadl_standard_plugins::standard_registry()`; runtime/devtools use runtime/analyzer APIs unchanged and continue working because examples/models already declare `@dadl/preset-app`.
- **Tests** -> decision: move standard registry list/preset tests to `dadl-standard-plugins`; kernel tests use custom manifests; add std package test that empty kernel rejects preset and package resolves preset/lock/hash; analyzer/CLI existing tests remain green.
- **Implementation extraction scope** -> decision: this change extracts manifest/preset/package ownership only; moving existing validator/runtime implementations into plugin modules remains incremental follow-up and is recorded on roadmap.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Moving analyzer/runtime code into plugin crates | Full implementation isolation | Incremental follow-up; behavior unchanged | architect |
| External plugin loading | Third-party packages | Out of scope (P-07) | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
