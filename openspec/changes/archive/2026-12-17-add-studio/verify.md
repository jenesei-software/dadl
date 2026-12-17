# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: .gitignore, Cargo.toml, Cargo.lock, crates/dadl-runtime/**, apps/studio/**, package.json, pnpm-lock.yaml, docs/**, README.md

Planning fingerprint: `sha256:929709999b0ed55ef959ff45b9ebc25d151eadbc7ee1111f5e73222af08c262e`

Implementation fingerprint: `sha256:b4d74210a1b5b51f22781551c5b54e87fac11a22f9358678b50a2bf1bcc017f3`

## Acceptance criteria

- [x] Dev endpoints validate/analyze source, return model+inspect/diagnostics, graph report, eval result/errors, and templates with structured request errors - evidence: `crates/dadl-runtime/tests/dev_api.rs` 3 tests cover `/api/dev/check` valid/invalid + inspect, `/api/dev/templates`, `/api/dev/graph` nodes/deps/order, `/api/dev/eval` computed-field success and tool error, invalid model diagnostics, malformed JSON/missing fields/format/context 400 errors; runtime active permissions model served dev endpoints without actor.
- [x] Studio loads templates/opens files, debounces validation, displays diagnostics, inspector data, SVG/list dependency graph, and expression debugger results/errors including JSON context validation - evidence: `apps/studio/src/App.test.tsx` 4 tests cover default template load, valid badge/inspector/graph SVG+list, invalid diagnostics + cleared panels, template select/load + JSON file open/format switch, expression success payload/result/type/refs, tool error, local `INVALID_CONTEXT` without extra request.
- [x] Studio passes Vitest tests and builds with TypeScript + Vite; root studio scripts work; built dist works with `--web-dir` - evidence: `pnpm --dir apps/studio test` 4 passed; `pnpm --dir apps/studio build` (`tsc --noEmit && vite build`) emitted `dist/index.html` + assets; root scripts `studio:dev/build/test` added; Vite proxy `/api`/`/health` -> `127.0.0.1:3000`; existing web hosting tests cover `--web-dir`.
- [x] Docs updated; Rust workspace/frontend/CLI tests and SDD checks pass - evidence: new `docs/studio.md`, `docs/runtime.md` dev endpoints warning, `docs/devtools.md` Studio section, `docs/data-engine.md` Stage 9 item, README usage/scripts/docs link/diagram; fmt/clippy/cargo test 136 passed, Studio 4 + web runtime 7 tests passed, OpenSpec/sdd-state checks pass.

## OpenSpec scenarios

### dadl-dev-api

- [x] Dev check and template endpoints / Check valid and invalid documents - evidence: dev_api test asserts valid response model/inspect/computed count and invalid response diagnostics/null model/inspect.
- [x] Dev check and template endpoints / Templates and malformed requests - evidence: templates endpoint returns blank/issue-tracker with descriptions/sources; malformed JSON returns 400 INVALID_JSON.
- [x] Dev graph and expression evaluation endpoints / Graph report from dev endpoint - evidence: graph test asserts entity, evaluation order length, `doubled` dependencies, `subtotal` external inputs.
- [x] Dev graph and expression evaluation endpoints / Evaluation success and tool error - evidence: eval test asserts decimal 42 result/references; unknown entity returns `valid:false`, empty diagnostics, error `DADL_UNKNOWN_ENTITY`; invalid model returns diagnostics/null result/error.
- [x] Dev endpoint request errors / Missing required fields rejected - evidence: test asserts missing source/entity and bad format/context return 400 `INVALID_BODY`/`INVALID_FORMAT`.
- [x] Dev endpoint request errors / No actor header required - evidence: dev_api runtime uses permissions-enabled Issue Tracker active model and all dev requests succeed without `X-DADL-Actor`.

### dadl-studio

- [x] Studio editor and live validation / Template loads and validates - evidence: Studio test awaits "Model valid", textarea equals template source, inspector text contains application/entities/computed/permissions/workflows/views.
- [x] Studio editor and live validation / Invalid model shows diagnostics - evidence: invalid source test shows `DADL_INVALID_VALUE`, `1 error`, path/message, inspector "No valid model.", graph "No graph for an invalid model.".
- [x] Dependency graph viewer and expression debugger / Graph renders computed dependencies - evidence: graph panel test asserts SVG role img label for issue, `display = title`, external inputs, evaluation order.
- [x] Dependency graph viewer and expression debugger / Expression debugger evaluates and reports errors - evidence: eval test asserts result `"Demo"`/type/refs and request body; missing expression shows `DADL_INVALID_EXPRESSION`; invalid JSON context shows `INVALID_CONTEXT` locally without new eval call.
- [x] Studio development and production hosting / Studio tests and production build - evidence: `pnpm --dir apps/studio test` 4 passed and build succeeded with dist output; root scripts present.
- [x] Studio development and production hosting / Studio dev proxy and static hosting - evidence: `apps/studio/vite.config.ts` proxies `/api`/`/health` to `http://127.0.0.1:3000`; built dist compatible with tested `dadl-runtime --web-dir` static hosting (`web_hosting.rs`).

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 136 tests total (including 3 dev API tests)
- `cargo test -p dadl-runtime --test dev_api`: 3 passed
- `pnpm --dir apps/studio test`: 4 passed
- `pnpm --dir apps/studio build`: passed
- `pnpm --dir apps/web-runtime test`: 7 passed
- `pnpm --install` workspace lock updated for `apps/studio`
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. Dev endpoints are intentionally unauthenticated local tooling endpoints; documented as dev-only with a security warning in `docs/studio.md` and `docs/runtime.md`.

## Residual gaps

- None for this change. Browser save-to-disk/multi-file workspace, LSP/autocomplete, breakpoint debugger, authenticated dev endpoints, and runtime model hot reload remain follow-ups.
