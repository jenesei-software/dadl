# Plan

## Approach

1. **Frontend workspace setup**:
   - root `pnpm-workspace.yaml` (`apps/*`), minimal root `package.json` with scripts
     (`web:dev`, `web:build`, `web:test`), `.gitignore` entries for `node_modules/` and
     `apps/web-runtime/dist/`;
   - `apps/web-runtime/package.json` dependencies (`react`, `react-dom`), dev deps
     (`vite`, `@vitejs/plugin-react`, `typescript`, `vitest`, `jsdom`,
     `@testing-library/react`, `@testing-library/jest-dom`, `@testing-library/user-event`,
     types), `tsconfig.json`, `vite.config.ts` (react plugin, `/api` + `/health` proxy to
     `http://127.0.0.1:3000`, Vitest jsdom + setup), `index.html`.
2. **Web runtime implementation**:
   - `src/model.ts`: TypeScript interfaces for `ApplicationModel`, views pages,
     actions, conditions, filters, record/page/error JSON;
   - `src/api.ts`: `DadalApi` client wrapping fetch with base URL, actor header helper,
     `fetchModel`, `query`, `get`, `create`, `update`, `delete` and structured error
     parsing (`ApiError` with status/code/message);
   - `src/conditions.ts`: `recordContext`, `evaluateCondition` for
     `eq/ne/lt/lte/gt/gte/in/isnull` with null/array/scalar handling;
   - `src/App.tsx`: load model, actor state/localStorage/query param, error banner,
     navigation, route state `{pageId, recordId?, mode?}`, dispatch page component,
     empty-state when no views;
   - `src/TablePage.tsx`: query/filter/pagination state, typed filter inputs with
     declared operators, columns with visible_when/labels, actions create/view/edit/
     delete/back, row actions, loading/error handling, refresh after delete;
   - `src/CardPage.tsx`: fetch record, conditional fields, computed/format values,
     actions edit/delete/back;
   - `src/FormPage.tsx`: fetch record for edit, reference option loading, typed inputs,
     draft state, visible_when evaluation, submit create/update with version, error
     display, success navigation to card/cancel/default;
   - `src/format.ts` or helpers for labels/values/types; `src/styles.css`.
3. **Tests** (`src/App.test.tsx` + setup):
   - stateful fake fetch API holding records and enforcing actor header; fixture model
     with issue table/form/card, filters, conditional resolution column/field/actions,
     enum/reference/boolean/number fields, workflow-like 409 error path;
   - tests: actor auth flow/error; navigation/model empty-state; table computed values,
     conditional column/action, filters+pagination; create form conditional field and
     POST payload; edit form sends version and shows 409 workflow error; card fields/
     computed/delete/back; model without views message.
4. **Runtime static hosting**:
   - add workspace dep `tower-http = { version = "0.7", features = ["fs"] }` to
     `dadl-runtime`;
   - add `crates/dadl-runtime/src/web.rs` with `router_with_web_dir(runtime, dir)` or
     `attach_web_dir(router, dir)` using `ServeDir`/`ServeFile` index fallback;
   - expose `Runtime::router_with_web_dir(&self, web_dir: &Path) -> Result<Router, RuntimeError>`
     (validate directory exists);
   - main `--web-dir` flag: validate directory, use router_with_web_dir, serve;
   - test `crates/dadl-runtime/tests/web_hosting.rs`: create temp dir with index.html
     and asset, verify `/` & asset, SPA fallback `/foo/bar`, `/api/model` & `/health`
     precedence, missing dir error.
5. **Docs**:
   - new `docs/web-runtime.md`: overview, dev server/proxy, build + `--web-dir`,
     actor setup, Issue Tracker walkthrough (seed actor/role, open UI, navigation,
     filters, create/edit workflow, delete), component/condition/action behavior,
     tests/commands, limitations;
   - README: runtime UI link/usage and diagram/status;
   - `docs/runtime.md`: `--web-dir` flag, static hosting section, UI link;
   - `docs/data-engine.md` §9 status Stage 8 implemented.

## Affected files and modules

- `pnpm-workspace.yaml`, `package.json`, `pnpm-lock.yaml`, `.gitignore`
- `apps/web-runtime/**`
- `Cargo.toml`, `crates/dadl-runtime/Cargo.toml`,
  `crates/dadl-runtime/src/{lib,runtime,main,web}.rs`,
  `crates/dadl-runtime/tests/web_hosting.rs`
- `docs/web-runtime.md`, `docs/runtime.md`, `docs/data-engine.md`, `README.md`

## Documentation impact

- `docs/web-runtime.md` (new), `docs/runtime.md`, `docs/data-engine.md`, `README.md`
  as described above.

## Decisions and alternatives

- **Vite + React + TypeScript** -> matches concept stack and works with same-origin API
  and static build served by Rust runtime; alternative server-rendered HTML rejected
  because Stage 8 explicitly targets React.
- **Declarative `visible_when` client evaluator** -> no JS execution from model and no
  TS reimplementation of full expression engine; backend validation remains authoritative.
- **Stateful fake API tests** -> deterministic jsdom component coverage without needing
  browser downloads; build + Rust static hosting tests cover bundling/serving.
- **Same-origin static hosting via `--web-dir`** -> achieves one runtime command for
  API + UI after `pnpm build`; dev server proxy covers local iteration.

## Compatibility, risks, and rollback

- **Compatibility:** Rust API behavior unchanged unless `--web-dir` passed; no schema
  changes; existing Cargo workspace remains default build. Frontend adds pnpm workspace
  files and `node_modules` ignored.
- **Risk: actor header missing** -> UI displays structured 401 error and actor input;
  docs explain seeding; tests cover auth flow.
- **Risk: type conversion drift** -> form payload parsing mirrors backend JSON types
  (decimal string/number, integer number, boolean, UUID string, null) with tests.
- **Risk: build/test tooling** -> scripts in `apps/web-runtime/package.json`; versions
  pinned in `pnpm-lock.yaml`.
- **Rollback:** remove `apps/web-runtime`, pnpm workspace files, `--web-dir` static
  hosting, and docs; backend unaffected.

## Open assumptions

- `clarify.md` records UI semantics, actor handling, form/table/action behavior,
  static hosting, and deferrals (Studio, token login UI, browser E2E).

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL`
- `cargo test -p dadl-runtime`
- `pnpm --dir apps/web-runtime install` / `pnpm --dir apps/web-runtime test` /
  `pnpm --dir apps/web-runtime build`
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
