# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-devtools/src/{lib.rs,eval.rs,complete.rs,trace.rs}, crates/dadl-runtime/src/{dev.rs,api.rs}, crates/dadl-runtime/tests/dev_api.rs, apps/studio/src/{model.ts,api.ts,workspace.ts,ModelEditor.tsx,DebugPanel.tsx,App.tsx,styles.css,App.test.tsx}, docs/{studio.md,runtime.md,roadmap.md}

Planning fingerprint: `sha256:d1cc714151b9c53f92b6a0156aedb624dc51dda9be115ed4a004fd5139a56bb9`

Implementation fingerprint: `sha256:378b47e9c48c64ed96043f462aa6ad0a14772a780910c91f4da623878d70508e`

## Acceptance criteria

- [x] Devtools/runtime completion endpoint with context-aware fields/functions/keywords/reference paths and invalid-model fallback - evidence: `dev_complete_and_trace_endpoints` passes: `owner.` returns `owner.name` field completion; prefix `ver` returns `version`; invalid model returns valid false + diagnostics + completions array; non-numeric line returns 400 INVALID_BODY.
- [x] Devtools/runtime computed-field trace endpoint with evaluation-order steps, source line mapping, dependencies/external inputs/values, step errors and context/entity errors - evidence: same test asserts steps `summary` (line 19, `Fix by Ada`, external input `owner.name`) then `shout` (line 22, `FIX BY ADA`, dependency `summary`); null title yields one step with `DADL_EVAL_ERROR` and report error; unknown context field returns `valid:false`, trace null, `DADL_INVALID_CONTEXT`.
- [x] Studio ModelEditor autocomplete (button/Ctrl+Space, listbox, token replacement), line-number breakpoint gutter with per-file persisted breakpoints, DebugPanel pause/step/continue/stop and local invalid context - evidence: Studio tests `autocompletes partial tokens and toggles per-file breakpoints` and `pauses, steps, continues, and stops breakpoint debugging` pass (inserts `string` replacing `str`, complete request line 9/column 19, breakpoint 8 persisted; local INVALID_CONTEXT no trace request; pauses line 10, Step to line 12, Continue completes, Stop clears; trace payload asserted).
- [x] Docs updated (`docs/studio.md`, `docs/runtime.md`, `docs/roadmap.md`) - evidence: dev endpoint/editor/debugger behavior and X-01 completion documented.

## OpenSpec scenarios

### dadl-dev-api

- [x] Dev completion endpoint / Context-aware completion suggestions - evidence: complete endpoint tests passed.
- [x] Dev computed-field trace endpoint / Trace computed fields and report evaluation errors - evidence: trace endpoint tests passed.

### dadl-studio

- [x] Studio editor autocomplete and breakpoints / Autocomplete inserts suggestions and breakpoints toggle - evidence: autocomplete/breakpoint test passed.
- [x] Studio breakpoint debugger panel / Pause at breakpoint and continue/step - evidence: breakpoint debugger test passed.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/studio test` / `build`: 11 passed / passed
- `pnpm --dir apps/web-runtime test` / `build`: 13 passed / passed
- `pnpm --dir apps/website test` / `build`: 20 passed / passed; `pnpm website:parity`: 3 passed
- `node scripts/check-change-size.mjs`, OpenSpec strict validate/archive, `sdd-state check`: passed

## Specification deviations

- LSP-style completion/trace are exposed as runtime dev HTTP endpoints consumed by Studio rather than a separate stdio JSON-RPC LSP server; breakpoint debugging controls stepping over deterministic precomputed computed-field trace steps, with YAML/JSON line mapping heuristic.

## Residual gaps

- External stdio LSP transport and live stepping of arbitrary expression/workflow evaluations remain optional future extensions.
