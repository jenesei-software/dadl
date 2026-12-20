# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: package.json, .gitignore, .github/workflows/ci.yml, .github/workflows/website-pages.yml, README.md, docs/roadmap.md

Planning fingerprint: `sha256:140d8bdf1e066550440fd4129623e79c0b25afbfd5a788c79e43faff4cdf9ef1`

Implementation fingerprint: `sha256:c95814efd959ae4301fb24217f6146b4dc22ff4578b03871d997b44276271ec5`

## Acceptance criteria

- [x] Root `website:build:dadl` script emits static declarative site into ignored `dist-site/` - evidence: local run exit 0, report pages/assets, `dist-site/index.html`, docs pages, CSS/wordmark assets present.
- [x] CI workflow runs Rust fmt/clippy/tests with PostgreSQL service, frontend tests/builds for web-runtime/studio/website, parity, and uploads static site artifact - evidence: `.github/workflows/ci.yml` jobs rust/web/website-artifact; local commands correspond and pass.
- [x] GitHub Pages workflow builds static site and deploys via Pages actions with root/custom-domain caveat documented - evidence: `.github/workflows/website-pages.yml`; README caveat.
- [x] Docs updated and checks pass - evidence: README/docs roadmap; checks below.

## OpenSpec scenarios

### dadl-website

- [x] Website CI and static deployment workflow / Local static website build script works - evidence: `pnpm website:build:dadl` produced `dist-site` with index/docs/assets.
- [x] Website CI and static deployment workflow / CI validates the full workspace and website - evidence: workflow YAML defines rust (PostgreSQL service), web (tests/builds/parity), artifact upload; local equivalent commands all passed.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/website test`: 13 passed; build passed
- `pnpm website:parity`: 3 passed
- `pnpm --dir apps/web-runtime test`: 7 passed; build passed
- `pnpm --dir apps/studio test`: 4 passed; build passed
- `pnpm website:build:dadl`: exit 0; `dist-site` produced
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-website-ci --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. Browser E2E suite is not added in this slice; Pages requires domain root/custom domain due root-absolute links.

## Residual gaps

- Browser E2E automation and project-subpath Pages support remain follow-ups; other backlog items remain.
