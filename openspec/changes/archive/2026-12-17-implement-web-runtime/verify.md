# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: apps/web-runtime/**, package.json, pnpm-workspace.yaml, pnpm-lock.yaml, .gitignore, Cargo.toml, Cargo.lock, crates/dadl-runtime/**, docs/**, README.md

Planning fingerprint: `sha256:10ad6cd124f3490257c7152c969586fe0e6bf7de09d9da4f71a49fc941bec588`

Implementation fingerprint: `sha256:a4731e51c8e1d268755901ee7c4212894a30c14003d2595461ba9083c70e0a47`

## Acceptance criteria

- [x] `apps/web-runtime` builds with TypeScript + Vite and passes Vitest tests - evidence: `pnpm --dir apps/web-runtime test` 7 passed; `pnpm --dir apps/web-runtime build` (`tsc --noEmit && vite build`) produced `dist/index.html` and assets.
- [x] App loads `/api/model`, renders navigation and views pages, evaluates `visible_when`, filters via query endpoint, performs create/edit/delete actions, sends `X-DADL-Actor`, and displays API errors - evidence: `src/App.test.tsx` covers model/navigation/401 actor flow/header propagation, table computed values/conditional columns/actions, typed filter query, pagination, create conditional fields/POST payload, edit PATCH version/409 workflow error/success navigation, card fields/conditions/delete/back, empty no-views state.
- [x] `dadl-runtime --web-dir` serves built assets/index fallback while API routes remain functional; Rust tests cover it - evidence: `Runtime::router_with_web_dir`, `web.rs` ServeDir/ServeFile fallback, CLI flag `--web-dir`, and `crates/dadl-runtime/tests/web_hosting.rs` asserting assets, SPA fallback, `/api/model`/`/health` precedence, missing-dir `RuntimeError::Io`.
- [x] Docs (`docs/web-runtime.md`, README, `docs/runtime.md`, `docs/data-engine.md`) document running the Issue Tracker UI/API end-to-end and deferred work - evidence: new `docs/web-runtime.md` with commands/dev proxy/static hosting/actor seed SQL/walkthrough/behavior/limitations; README link/usage/diagram; `docs/runtime.md` `--web-dir`/UI note; `docs/data-engine.md` §9 status.
- [x] Existing workspace tests, new frontend tests, fmt/clippy, and SDD checks pass - evidence: `cargo test --workspace` with PostgreSQL env passed 129 tests; `pnpm test` 7 passed; `pnpm build` passed; fmt/clippy/openspec/sdd-state pass.

## OpenSpec scenarios

### dadl-web-runtime

- [x] Model-driven shell and actor handling / Model loads with navigation and actor - evidence: shell/401 test asserts heading, Issues/Users navigation, actor input persisted to localStorage, and admin actor header sent on query calls.
- [x] Model-driven shell and actor handling / Authorization or validation error is shown - evidence: missing actor alert `UNAUTHENTICATED: missing actor`; edit test displays `INVALID_TRANSITION` while form remains.
- [x] Model-driven shell and actor handling / Model without views shows empty state - evidence: `FakeApi(false)` test asserts "does not declare any views" message.
- [x] Table and card rendering with filters and conditions / Table renders computed values and conditional elements - evidence: table test asserts computed display cells, Resolution header visibility, Delete hidden on done row and shown on open row.
- [x] Table and card rendering with filters and conditions / Typed filter query and pagination update the table - evidence: status eq filter asserts exact query body and hides Resolution/removes Done bug; Clear restores; pagination test asserts `1-20 of 25` -> Next `21-25 of 25` and offset 20 query.
- [x] Table and card rendering with filters and conditions / Card shows details and actions navigate or mutate - evidence: card test asserts done card resolution/display, hidden Delete, Back to table, open card hidden resolution, Delete removes record and sends DELETE.
- [x] Forms and write actions / Create form submits typed payload - evidence: create test toggles conditional Resolution field with status and asserts POST payload `{title, assignee:null, status:"open"}` without hidden resolution, then navigates to Issue Detail card.
- [x] Forms and write actions / Edit form sends version and shows workflow rejection - evidence: edit test asserts PATCH body includes `version:1` and fields, error banner `INVALID_TRANSITION`, then allowed in_progress update navigates card.
- [x] Forms and write actions / Conditional form fields follow draft state - evidence: create/edit tests select status done -> Resolution appears; status open -> Resolution disappears; hidden field omitted from POST payload.

### dadl-runtime-api

- [x] Static web runtime hosting / Static assets and SPA fallback are served - evidence: `web_hosting.rs` GET `/`, `/assets/app.js`, `/some/client/route` return expected contents.
- [x] Static web runtime hosting / API routes keep precedence - evidence: `web_hosting.rs` GET `/api/model` and `/health` return API JSON with static hosting enabled.
- [x] Static web runtime hosting / Missing web directory fails startup - evidence: `router_with_web_dir(&missing)` returns `Err(RuntimeError::Io(_))`.

## Checks

- `pnpm --dir apps/web-runtime test`: 7 passed
- `pnpm --dir apps/web-runtime build` (`tsc --noEmit && vite build`): passed
- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `cargo test --workspace` with `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test`: passed 129 tests total
- `cargo run -p dadl-cli -- check examples/issue-tracker/dadl.yaml` and `.json`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 schema validate sdd-loop --verbose`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed
- `node scripts/sdd-state.mjs check`: passed after writing this CURRENT verification with matching fingerprints

## Specification deviations

- None. Web runtime uses component tests with a stateful fake API rather than browser E2E; components/behaviors and production build are covered as specified in `clarify.md`.

## Residual gaps

- None for this change. DADL Studio visual editor (Stage 9), themes/custom components, nested layouts, token/login UI, record/field-level UI permission hints, browser E2E automation, and backend record-level filtering remain follow-ups.
