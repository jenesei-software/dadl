# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: .agents/rules/sdd.md, .github/workflows/ci.yml, AGENTS.md, README.md, docs/backlog.json, docs/en-US/README.md, docs/en-US/roadmap.md, docs/ru-RU/README.md, docs/ru-RU/roadmap.md, package.json, scripts/backlog.mjs, scripts/backlog.test.mjs

Planning fingerprint: `sha256:c07a3810e0d516cb6dd9f381eb2778190e35b2c0252aa51acbf4bfcfc3fd25c3`

Implementation fingerprint: `sha256:c0b9be36fa2cce7b3158483f69791ed70f3c3cd911894f97375ea79d56e23456`

## Acceptance criteria

- [x] `docs/backlog.json` is the single canonical source for all roadmap backlog items and localized snapshot/next-step text, with unique IDs and valid dependency refs - evidence: `node scripts/backlog.mjs check` validates 31 items (all P/D/R/X/Q + planned P-09/P-10) with bilingual fields and dependency references; `backlog.test.mjs` negative validation test covers duplicate IDs, invalid status, missing localization, and unknown dependency.
- [x] `node scripts/backlog.mjs render` deterministically writes both localized roadmap docs, and `node scripts/backlog.mjs check` validates schema/content and detects stale generated pages without modifying files - evidence: `node scripts/backlog.mjs render`/`check` pass; `backlog.test.mjs` asserts deterministic re-render, stale detection without overwriting, and missing page detection.
- [x] Generated roadmap pages keep required headings/content, remain linked/rendered by the bilingual docs portal, and include P-09/P-10 planned items - evidence: `docs/en-US/roadmap.md` and `docs/ru-RU/roadmap.md` generated with P-09/P-10; `pnpm --dir apps/website test` (26 passed) and `pnpm website:parity` (4 passed) pass.
- [x] Root package scripts, CI, README/docs instructions document and enforce the centralized backlog workflow - evidence: `package.json` `backlog:check/render/test` scripts, `.github/workflows/ci.yml` runs `node scripts/backlog.mjs check` and `node --test scripts/backlog.test.mjs`, README en-US/ru-RU + AGENTS + SDD rules document canonical source/generation.

## OpenSpec scenarios

### dadl-backlog

- [x] Canonical backlog source and validation / Valid canonical backlog accepted - evidence: `node scripts/backlog.mjs check` exits 0 reporting 31 items valid and generated roadmap pages current.
- [x] Canonical backlog source and validation / Invalid backlog rejected - evidence: `node --test scripts/backlog.test.mjs` invalid-backlog test passes for duplicate ID/status/localization/dependency errors.
- [x] Deterministic localized roadmap generation and drift check / Render generates both localized roadmap pages - evidence: `node scripts/backlog.mjs render` writes `docs/en-US/roadmap.md` and `docs/ru-RU/roadmap.md`; generated pages include English/Russian tables/status/snapshot/next step.
- [x] Deterministic localized roadmap generation and drift check / Stale or missing generated roadmap detected - evidence: `backlog.test.mjs` render/check test proves deterministic output, stale detection without mutation, and missing-file error.
- [x] Workspace and CI integration for centralized backlog / CI and docs use centralized backlog workflow - evidence: `.github/workflows/ci.yml` includes backlog check/test steps; README/AGENTS/rules updated; website tests and parity pass for generated roadmap pages.

## Checks

- `node scripts/backlog.mjs check`: passed (31 items valid and generated pages current)
- `node --test scripts/backlog.test.mjs`: 3 passed
- `pnpm --dir apps/website test`: 26 passed
- `pnpm website:parity`: 4 passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `node scripts/sdd-state.mjs check`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed (40/40)
- `node scripts/check-change-size.mjs`: passed (1 change within budget)

## Specification deviations

- None.

## Residual gaps

- Backlog is repository-local JSON + generated Markdown; GitHub Issues/Projects synchronization is intentionally out of scope.
