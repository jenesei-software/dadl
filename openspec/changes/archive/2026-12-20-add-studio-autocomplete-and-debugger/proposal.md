## Why

X-01 remaining gaps: Studio has no autocomplete/LSP-style suggestions while editing
model sources and no breakpoint debugger for computed-field evaluation.

## What Changes

- Add runtime dev endpoints `POST /api/dev/complete` (`{source, format?, line,
  column}` -> `{valid, diagnostics, completions}`) backed by `dadl-devtools`
  context-aware completions (YAML entity context, reference path traversal, field/
  function/keyword suggestions filtered by prefix) and `POST /api/dev/trace`
  (`{source, format?, entity, context?}` -> `{valid, diagnostics, trace, error?}`)
  returning ordered computed-field evaluation steps (field, expression, dependencies,
  external inputs, value/error, source line).
- Add Studio `ModelEditor` with line-number breakpoint gutter, completion popup
  (button + Ctrl+Space, arrow/Enter/Tab/Escape keys, token replacement) calling
  `/api/dev/complete`, per-file breakpoints persisted in workspace.
- Add Studio `DebugPanel`: entity/context, Start debug calling `/api/dev/trace`,
  pauses at breakpoint lines, Step/Continue/Stop controls, current expression/value/
  dependencies, executed step list, local invalid-context validation.
- Add runtime dev API tests and Studio tests; update docs/studio.md/docs/runtime.md/
  roadmap X-01 complete.

## Capabilities

- `dadl-dev-api` (modified): completion and trace dev endpoints.
- `dadl-studio` (modified): autocomplete editor and breakpoint debugger.

## Assumptions

- LSP-style support is exposed as runtime dev HTTP endpoints consumed by Studio (not a
  separate stdio JSON-RPC LSP server); breakpoint debugging precomputes deterministic
  computed-field trace steps and Studio controls pause/step/continue over them.
- Breakpoints apply to computed-field lines mapped from source; non-computed lines have
  no execution step to pause on.
