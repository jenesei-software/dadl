# Plan

## Approach

1. Add devtools completion/trace modules + refactor eval context prep; expose runtime
   dev endpoints `/api/dev/complete` and `/api/dev/trace` with docs/tests.
2. Add Studio API/types, workspace breakpoints, ModelEditor autocomplete/gutter,
   DebugPanel breakpoint stepping, App wiring/styles.
3. Add Studio/runtime tests; update docs/studio.md/docs/runtime.md/roadmap; full checks.

## Affected files

- `crates/dadl-devtools/src/{lib.rs,eval.rs,complete.rs,trace.rs}`
- `crates/dadl-runtime/src/{dev.rs,api.rs}`, `crates/dadl-runtime/tests/dev_api.rs`
- `apps/studio/src/{model.ts,api.ts,workspace.ts,ModelEditor.tsx,DebugPanel.tsx,App.tsx,styles.css,App.test.tsx}`
- `docs/{studio.md,runtime.md,roadmap.md}`

## Documentation impact

- `docs/studio.md`: autocomplete/breakpoint editor/debugger behavior, tests, remove
  limitations.
- `docs/runtime.md`: `/api/dev/complete` and `/api/dev/trace` rows/behavior notes.
- `docs/roadmap.md`: X-01 complete.

## Decisions and alternatives

- Completion/trace logic lives in `dadl-devtools` for reuse and deterministic tests;
  runtime exposes HTTP wrappers with diagnostics/error envelopes.
- Trace is deterministic precomputed evaluation order; Studio implements
  breakpoint pause/step/continue semantics over returned steps with source line mapping.
- `ModelEditor` keeps a controlled textarea for testability/compatibility while adding
  gutter/autocomplete popup instead of adding a heavy editor dependency.

## Compatibility, risks, rollback

- Additive dev endpoints/Studio components/workspace field; existing tests/aria labels
  (`Model source`, `Open model file`, `Format`) preserved.
- Risk: source line mapping is heuristic for YAML/JSON; UI still shows steps without
  lines if not found.
- Rollback: remove endpoints/devtools modules/Studio components/types/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- studio/web/website tests/build/parity, OpenSpec strict validation/change-size/sdd-state
