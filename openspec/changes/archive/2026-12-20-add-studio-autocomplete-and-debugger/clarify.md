# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Devtools complete** -> decision: new `dadl-devtools/src/complete.rs` `complete_model(model: Option<&ApplicationModel>, source, line: usize (1-based), column: usize (0-based char)) -> Vec<CompletionItem>`; extract token backward [A-Za-z0-9_.]; if token has dot resolve base segments through current YAML entity reference fields to target entity fields (or entity name prefix if no current entity); else suggest root keywords, expression functions lower/upper/length/concat/contains/startsWith/endsWith/coalesce, entity names/current fields filtered case-insensitively prefix, dedupe/sort; CompletionItem {label,kind,detail?,insert_text?}. Runtime dev complete route validates line/column non-negative ints default 1/0, calls check_document, returns valid/diagnostics/completions.
- **Devtools trace** -> decision: new `dadl-devtools/src/trace.rs` reuse refactored eval prepare helper; DependencyGraph evaluation order; TraceStep {field,expression,dependencies,external_inputs,value?:Value,error?:ToolError}; TraceReport {entity,steps,values:BTreeMap<String,Value>,error?:ToolError}; evaluate each step inserting values into context; on eval error set step/report error and stop; context errors/unknown entity compile errors return Err ToolError. Runtime dev trace route maps source line per step via YAML/JSON key scan `find_field_line(source, entity, field)`; returns {valid, diagnostics, trace, error?}; invalid model valid:false trace:null; model/runtime tool error valid:false trace:null error:{code,message}.
- **Studio API/types** -> decision: model.ts CompletionItem/CompleteResponse/TraceStep/TraceReport/TraceResponse; api.ts complete(source,format,line,column) POST /api/dev/complete, trace(source,format,entity,context) POST /api/dev/trace.
- **Workspace breakpoints** -> decision: WorkspaceFile adds breakpoints:number[] default []; loadStoredWorkspace accepts optional array; create initializes []; App toggles sorted unique lines for active file; persistence includes them.
- **ModelEditor component** -> decision: props value/onChange/breakpoints/onToggleBreakpoint/fetchCompletions; textarea ref + gutter buttons aria-label Toggle breakpoint line N aria-pressed; sync scroll; Complete suggestions button; Ctrl+Space opens; popup listbox aria-label Suggestions with option buttons; arrow/Enter/Tab/Escape keydown; insertion replaces regex /[A-Za-z0-9_.]*$/ token before selectionStart; cursor placed after insert; errors set small completion message.
- **DebugPanel component** -> decision: props api/source/format/entities/modelValid/breakpoints; entity select default first; context JSON textarea default {}; Start debug parses object local INVALID_CONTEXT; calls api.trace; valid trace sets steps/values, pausedIndex first step line in breakpoints or completed; paused display current step details + Computed values summary; buttons Step (next step or complete), Continue (next breakpoint or complete), Stop; completed message + all executed steps; step error banner; App renders panel; reuse existing panel styles.
- **Tests/docs** -> decision: dev_api tests complete with field/reference path/prefix + trace order/line/context error; Studio App.test FakeStudioApi handlers + autocomplete insertion via button and breakpoint pause/step/continue/stop + invalid context local; docs/studio.md & docs/runtime.md endpoint/features/limitations; roadmap X-01 complete.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| True stdio LSP protocol / live stepping of arbitrary expressions/workflow guards | Editor integration | HTTP dev endpoints + computed trace/Studio breakpoint controls implemented; external LSP transport remains future | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
