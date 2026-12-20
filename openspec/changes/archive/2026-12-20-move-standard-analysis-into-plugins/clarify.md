# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Support crate** -> decision: new `dadl-analyzer-support` crate owns AnalysisContext (`diagnostics`, duplicate id sets, error/optional-id/application/field type/bool/values/target/default validation, date/rfc3339 parsing) and computed env helpers (`field_env_type`, `declared_computed_value_type`, `value_type_name`); analyzer/standard plugins share it.
- **Kernel hooks** -> decision: add `SectionContribution` enum (Entities/Permissions/Workflows/Views) and Plugin methods `compile_section(&self, section, root, model, diagnostics) -> Option<SectionContribution>` default None and `validate_model(&self, model, diagnostics)` default no-op.
- **Plugin implementations** -> decision: move analyzer methods into `dadl-standard-plugins/src/sections/{entities,permissions,workflows,views,computed}.rs` extension trait on AnalysisContext; standard plugin structs implement hooks; standard_registry registers implementations.
- **Analyzer orchestration** -> decision: analyze_root does plugin resolution/gating, version/application via AnalysisContext, iterates entities/permissions/workflows/views in order calling enabled provider compile_section and applying contribution, then runs validate_model on resolved plugins. Removes hardcoded validators; keeps policy/entity type environment APIs using support field_env_type.
- **Compatibility** -> decision: diagnostics codes/paths and normalized model unchanged; site/docs/wordmark validate_section hooks stay; analyzer check_document still standard registry.
- **Tests/docs** -> decision: existing analyzer/standard plugin tests pass; add test that disabled standard plugin doesn't emit section parser diagnostics; response plugin hook tests; update docs/plugins.md mention feature extraction completed and roadmap P-03 note.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Runtime/HTTP/storage plugin manifest catalog | Runtime still native crates | Follow-up change `complete-standard-plugin-catalog` if required | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
