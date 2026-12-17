# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Library layout** -> decision: new `crates/dadl-devtools` owns inspect/graph/eval/templates logic so CLI and future Studio HTTP dev endpoints share behavior; analyzer exposes `entity_type_environment` helper.
- **Inspect output** -> decision: human summary lines plus JSON `InspectReport` with application/entities/fields/computed count, permissions policies, workflows transitions/set, views navigation/pages/fields/filters/actions; invalid model uses existing diagnostics output/exit 1.
- **Graph formats** -> decision: `--format human|json|mermaid`; report per entity includes computed node expression, internal dependencies, external inputs, deterministic evaluation order; Mermaid `flowchart LR` edges dependency -> dependent.
- **Eval syntax/semantics** -> decision: `dadl eval <path> --entity <entity> --expression <expr> [--context <json>] [--format human|json]`; context is JSON object keyed by entity fields, missing fields null/default, references accept object/null with null-shape fallback, decimals/dates converted by model field types; result/type/references reported.
- **Eval errors** -> decision: ToolError codes `DADL_UNKNOWN_ENTITY`, `DADL_INVALID_CONTEXT`, `DADL_INVALID_EXPRESSION`, `DADL_EVAL_ERROR`; human errors on stderr or JSON `{valid:false,error:{code,message}}` on stdout; exit 1.
- **Templates** -> decision: root `templates/blank/dadl.yaml` and `templates/issue-tracker/dadl.yaml` embedded via include_str; `dadl init <dir> [--template blank|issue-tracker]` default blank; create dir if absent; refuse if `dadl.yaml` exists; exit 1 on IO/existing errors.
- **Dev server/hot reload** -> decision: covered by Vite dev servers in `apps/web-runtime` and upcoming `apps/studio` (HMR/proxy); CLI change focuses on inspect/graph/eval/init.
- **Out of scope** -> decision: HTTP dev endpoints/Studio editor next change; file watchers/breakpoint debugger deferred.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| HTTP dev API and Studio | Browser tooling | Next change `add-studio` | architect |
| Runtime model hot reload | Server dev loop | Vite HMR for UI; backend restart for model changes | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
