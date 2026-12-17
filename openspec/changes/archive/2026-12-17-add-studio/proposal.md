## Goal

Complete Stage 9 with the browser half of Developer Experience: unauthenticated local
dev HTTP endpoints (`/api/dev/check`, `/api/dev/graph`, `/api/dev/eval`,
`/api/dev/templates`) over `dadl-devtools`, and a DADL Studio React editor with live
validation, diagnostics, model inspector, dependency graph viewer, and expression
debugger.

## Context

`dadl-devtools` and CLI inspect/graph/eval/init are implemented. The remaining Stage 9
editor requirement is DADL Studio. Studio needs model analysis/graph/evaluation in the
browser without bundling Rust/WASM; the runtime already has the analyzer/devtools, so
local dev endpoints expose them to a Vite React app in `apps/studio` (served by Vite
dev server with `/api` proxy or built and hosted by `dadl-runtime --web-dir`).

## In scope / out of scope

### In scope

- Runtime dev endpoints in `crates/dadl-runtime/src/dev.rs` + router:
  - `POST /api/dev/check` `{source, format?}` -> `{valid, diagnostics, model, inspect}`;
  - `POST /api/dev/graph` `{source, format?}` -> `{valid, diagnostics, graph, error?}`;
  - `POST /api/dev/eval` `{source, format?, entity, expression, context?}` ->
    `{valid, diagnostics, result, error}`;
  - `GET /api/dev/templates` -> `{templates: [{name, description, source}]}`;
  - malformed JSON/body/format -> structured 400 errors; endpoints are open local dev
    tools (documented dev-only, independent of active model permissions).
- `apps/studio` React + TypeScript + Vite + Vitest app:
  - top bar with template selector/load, file open, format select, validation status;
  - model editor textarea with debounced `/api/dev/check`;
  - diagnostics panel (severity/code/path/message or valid status);
  - inspector panel (entities/fields/computed/permissions/workflows/views from check
    `inspect`);
  - dependency graph viewer SVG + accessible list from `/api/dev/graph`;
  - expression debugger (entity select, expression input, context JSON textarea,
    evaluate button calling `/api/dev/eval`, result value/type/references or error;
    invalid JSON context shown client-side);
  - root pnpm scripts `studio:dev`, `studio:build`, `studio:test`; Vite proxy
    `/api`/`/health` to `http://127.0.0.1:3000`; production build servable via
    `dadl-runtime --web-dir apps/studio/dist`.
- Tests: Rust dev API integration tests; Studio Vitest component tests with stateful
  fake API; `tsc --noEmit && vite build`.
- Docs: new `docs/studio.md`, README usage/scripts/docs link/diagram/status,
  `docs/runtime.md` dev endpoint section (dev-only warning), `docs/devtools.md` Studio
  reference, `docs/data-engine.md` Stage 9 status.

### Out of scope

- Saving files to disk from the browser, multi-file project workspaces, multi-user
  collaboration, inline code completion/LSP, breakpoint/stepping debugger.
- Authentication on `/api/dev/*` endpoints (local development only; must not be
  exposed publicly as-is).
- Runtime server model hot reload; editor live validation + Vite HMR cover dev loop.

## Acceptance criteria

- [ ] Dev endpoints validate/analyze source, return model+inspect/diagnostics, graph
  report, eval result/errors, and templates with structured request errors.
- [ ] Studio loads templates/opens files, debounces validation, displays diagnostics,
  inspector data, SVG/list dependency graph, and expression debugger results/errors
  including JSON context validation.
- [ ] Studio passes Vitest tests and builds with TypeScript + Vite; root studio scripts
  work; built dist works with `--web-dir`.
- [ ] Docs updated; Rust workspace/frontend/CLI tests and SDD checks pass.

## Capabilities

### New Capabilities

- `dadl-dev-api`: local runtime HTTP dev endpoints for check/inspect, graph,
  evaluation, and templates.
- `dadl-studio`: React DADL Studio editor with live validation, inspector, graph
  viewer, expression debugger, and dev/build hosting.

### Modified Capabilities

<!-- Leave empty when no existing requirements change. -->

## Assumptions

- Dev endpoints are unauthenticated local tooling endpoints; docs warn to expose them
  only in development/behind trusted boundaries.
- Studio uses `dadl-devtools` query logic via dev endpoints (no Rust/WASM in browser).
- `format` accepts `yaml`/`yml` or `json` (default `yaml`); model files opened in
  Studio set format from extension.
- `apps/studio` shares pnpm workspace/dependency lock with existing web runtime; no
  additional heavy editor dependency (plain textarea editor).
