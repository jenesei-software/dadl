# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Dev endpoints** -> decision: unauthenticated local endpoints under `/api/dev/*`; dev-only warning in docs; independent of active model permissions/actor.
- **Check response** -> decision: `{valid, diagnostics, model, inspect}`; `inspect` from `dadl-devtools::inspect_model`; invalid model returns `model:null, inspect:null`.
- **Graph response** -> decision: `{valid, diagnostics, graph}`; graph null on invalid model; tool errors `{valid:false, diagnostics:[], graph:null, error:{code,message}}`.
- **Eval response** -> decision: `{valid, diagnostics, result, error}`; invalid model returns `valid:false, diagnostics, result:null, error:null`; valid model tool errors return `valid:false, diagnostics:[], result:null, error`; success returns result report and `valid:true, error:null`.
- **Request validation** -> decision: JSON body must be object with string `source` (required), optional `format` yaml/yml/json default yaml; eval also string `entity`/`expression` and optional object `context` default `{}`; malformed JSON/fields/format -> 400 ApiError codes `INVALID_JSON`, `INVALID_BODY`, `INVALID_FORMAT`.
- **Templates endpoint** -> decision: `GET /api/dev/templates` returns embedded `TEMPLATES` name/description/source.
- **Studio architecture** -> decision: `apps/studio` React 19/TypeScript/Vite/Vitest; `App` shell + `InspectorPanel`, `GraphPanel`, `EvalPanel`, `DiagnosticsPanel`; plain textarea editor; stateful fake API tests; no heavy editor dependency.
- **Studio interactions** -> decision: templates fetched on mount with issue-tracker auto-loaded; template select + Load button; file input reads text and infers format; debounce 150ms for check; valid check triggers graph; invalid clears inspector/graph; eval button sends current source/format/entity/expression/parsed context; invalid context JSON shown locally.
- **Studio hosting** -> decision: Vite proxy `/api`/`/health` -> `127.0.0.1:3000`; build `tsc --noEmit && vite build`; root scripts `studio:dev/build/test`; production served via `dadl-runtime --web-dir apps/studio/dist`.
- **Docs** -> decision: new `docs/studio.md`, README links/scripts/diagram, `docs/runtime.md` dev endpoints warning, `docs/devtools.md` Studio section, `docs/data-engine.md` Stage 9 status.
- **Out of scope** -> decision: browser save-to-disk, multi-file projects, LSP/autocomplete, breakpoint debugger, dev endpoint auth.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Browser file write/save | Authoring workflow | Deferred; file open + editor copy/download manual | architect |
| Dev endpoint security | Deployment | Local dev only; warning documented | architect |
| Server hot reload | Backend dev loop | Vite HMR frontend; restart runtime for model changes | architect |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
