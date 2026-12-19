# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-plugin-site/src/site.rs, crates/dadl-runtime/src/web.rs, crates/dadl-runtime/tests/web_hosting.rs, crates/dadl-cli/tests/site_build_cli.rs, examples/website/dadl.yaml, docs/site.md, docs/devtools.md, docs/runtime.md, docs/wordmark-plugin.md, docs/roadmap.md, README.md

Planning fingerprint: `sha256:2a084275dae4487cc2aee2806708296fdc1a521176227431ce38c673a817b113`

Implementation fingerprint: `sha256:84044e9d0f157a4820995ce763745cc319833edece30a30d576cb85feae4fe82`

## Acceptance criteria

- [x] `site.not_found` validates declared page reference and build emits styled `404.html` in report with component/head support - evidence: site `builds_not_found_page_and_rejects_invalid_reference`; CLI website build asserts `404.html`, title/message/actions and report.
- [x] Runtime `--web-dir` serves `<dir>/404.html` with HTTP 404 for unknown non-API paths while preserving SPA fallback when absent and API precedence - evidence: runtime `web_hosting` tests `static_web_hosting_serves_static_404_when_present` and existing `static_web_hosting_serves_assets_spa_fallback_and_keeps_api_precedence`.
- [x] Website example includes not-found page/script/styles and builds all outputs - evidence: `examples/website/dadl.yaml` `not_found` + `assets/site.js` + CSS; CLI `build_renders_declarative_website_landing_and_docs` asserts report `404.html` and `assets/site.js`, script copy/selectors.
- [x] Tests/docs updated; fmt/clippy/workspace tests/website tests/build/OpenSpec checks pass - evidence: checks below.

## OpenSpec scenarios

### dadl-site-html-plugin

- [x] Static site build and CLI / Build renders pages and assets - evidence: existing site build tests pass; CLI site build tests pass.
- [x] Static site build and CLI / Build rejects invalid or unsafe input - evidence: existing site/CLI negative tests pass.
- [x] Static site build and CLI / Not-found page builds to 404.html - evidence: site `builds_not_found_page_and_rejects_invalid_reference`; CLI website build asserts `404.html`.
- [x] Static site build and CLI / Invalid not-found reference rejected - evidence: site test asserts `DADL_INVALID_SITE` at `site.not_found` for unknown page.

### dadl-runtime-api

- [x] Static web runtime hosting / Static assets and SPA fallback are served - evidence: existing `web_hosting` SPA test passes.
- [x] Static web runtime hosting / Static not-found page is served with 404 - evidence: `web_hosting` new test asserts `/docs/does-not-exist` -> 404 with `404.html` content; `/docs/` directory index 200.
- [x] Static web runtime hosting / API routes keep precedence - evidence: both `web_hosting` tests assert `/api/model` (and existing `/health`) succeed with 404.html present.
- [x] Static web runtime hosting / Missing web directory fails startup - evidence: existing `web_hosting` missing dir test passes.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (site 8, runtime web_hosting 2, CLI site_build_cli 5, analyzer 40, plus workspace data/postgres suites)
- `cargo run -q -p dadl-cli -- build examples/website/dadl.yaml --out <temp> --format json`: passed; report pages `404.html`, docs pages, `index.html`; assets include `assets/site.js`
- `pnpm --dir apps/website test`: 10 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-static-site-hosting --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Unknown docs paths serve the site-level `404.html` whose small script adapts title/message for `/docs/...`, rather than server-side per-doc not-found rendering.

## Residual gaps

- Full repository docs bundle parity in `examples/website` (local docs subset remains due to relative safe docs source paths) and real-browser visual/screenshot parity remain follow-ups.
