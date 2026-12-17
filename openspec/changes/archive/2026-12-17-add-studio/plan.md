# Plan

## Approach

1. **Runtime dev API** (`crates/dadl-runtime/src/dev.rs`, `api.rs`, `Cargo.toml`):
   - add `dadl-devtools` dependency;
   - request parsing helpers for JSON body/source/format/entity/expression/context with
     `ApiError` 400 codes (`INVALID_JSON`, `INVALID_BODY`, `INVALID_FORMAT`);
   - handlers:
     - `check`: `check_document` + `inspect_model` -> `{valid, diagnostics, model,
       inspect}`;
     - `graph`: `check_document` + `dependency_graph` -> `{valid, diagnostics, graph,
       error?}`;
     - `eval`: `check_document` + `evaluate_expression` -> `{valid, diagnostics,
       result, error}`;
     - `templates`: `TEMPLATES` -> `{templates}`.
   - register routes in `api::router` (`GET /api/dev/templates`, `POST /api/dev/check`,
     `POST /api/dev/graph`, `POST /api/dev/eval`).
   - test `crates/dadl-runtime/tests/dev_api.rs`: valid/invalid check + inspect,
     templates, graph deps/order, eval success/errors, malformed JSON/format/missing
     fields 400, permissions-enabled runtime dev endpoints open without actor.
2. **Studio app** (`apps/studio/**`):
   - package.json (`@dadl/studio`), tsconfig, vite config (react plugin, proxy
     `/api`/`/health` -> `127.0.0.1:3000`, Vitest jsdom setup), index.html,
     `src/main.tsx`, `src/styles.css`;
   - `src/model.ts`: dev API/check/template/inspect/graph/eval types;
   - `src/api.ts`: `StudioApi` fetch wrapper methods and `StudioApiError`;
   - components:
     - `App.tsx`: template fetch/select/load, file open, format select, debounced
       check, valid state, eval state wiring, layout;
     - `DiagnosticsPanel.tsx`: valid badge or diagnostic list;
     - `InspectorPanel.tsx`: entities/fields/computed/permissions/workflows/views;
     - `GraphPanel.tsx`: SVG graph per entity (rect/text/edge lines + accessible
       list/deps/order);
     - `EvalPanel.tsx`: entity/expression/context controls, local JSON parse check,
       result/type/references/error display;
   - root package.json scripts `studio:dev`, `studio:build`, `studio:test`.
3. **Studio tests** (`apps/studio/src/App.test.tsx` + test setup):
   - stateful fake API for `/api/dev/templates`, `/api/dev/check`, `/api/dev/graph`,
     `/api/dev/eval`;
   - tests: auto-load template + valid inspector/graph; invalid source diagnostics and
     cleared inspects; template load/file open; graph SVG/list; expression eval
     success + tool error + local invalid JSON context.
4. **Docs**:
   - new `docs/studio.md`: launch dev/static, endpoints, features, interactions,
     dev-only security note, limitations;
   - README scripts/docs link/diagram update/status;
   - `docs/runtime.md`: dev endpoint table/shapes + warning;
   - `docs/devtools.md`: Studio link/section;
   - `docs/data-engine.md` §9 Stage 9 status.

## Affected files and modules

- `crates/dadl-runtime/Cargo.toml`, `crates/dadl-runtime/src/{dev,api}.rs`,
  `crates/dadl-runtime/tests/dev_api.rs`
- `apps/studio/**`
- `package.json`, `pnpm-lock.yaml`
- `docs/studio.md`, `docs/runtime.md`, `docs/devtools.md`, `docs/data-engine.md`,
  `README.md`

## Documentation impact

- `docs/studio.md` (new), `docs/runtime.md`, `docs/devtools.md`,
  `docs/data-engine.md`, `README.md` as described above.

## Decisions and alternatives

- **HTTP dev endpoints instead of WASM** -> reuses Rust analyzer/devtools with no
  second parser/type-checker implementation; local dev warning documented.
- **Plain textarea editor** -> avoids heavy editor deps; live validation/diagnostics/
  inspector/graph/eval provide the core Studio experience; LSP/autocomplete deferred.
- **Debounced check + graph on valid** -> responsive typing; tests with fake API wait
  for settled state.
- **Stateful fake API tests** -> deterministic jsdom coverage; build + runtime static
  hosting already tested.

## Compatibility, risks, and rollback

- **Compatibility:** dev endpoints additive; existing runtime routes unchanged;
  Studio separate app under pnpm workspace.
- **Risk: dev endpoint exposure** -> explicitly local/unauthenticated; docs warn and
  production deployment should disable/restrict; rollback removes routes/app.
- **Risk: JSON context sync** -> Studio parses context locally and sends object;
  backend validates types and reports `DADL_INVALID_CONTEXT`.
- **Risk: SVG rendering** -> accessible list accompanies binary/visual rendering;
  tests assert both.
- **Rollback:** remove dev routes/module/tests and `apps/studio`, root studio scripts,
  docs; backend behavior otherwise unchanged.

## Open assumptions

- `clarify.md` records request/response shapes, Studio behavior, hosting, security
  boundary, and deferrals.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL`
- `cargo test -p dadl-runtime --test dev_api`
- `pnpm --dir apps/studio test` / `pnpm --dir apps/studio build`
- `pnpm --dir apps/web-runtime test` / build (regression)
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
