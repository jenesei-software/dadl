## Why

X-05: website build/parity and static DADL output exist but there is no CI or
deployment pipeline. Add GitHub Actions CI (Rust + PostgreSQL service, all frontend
tests/builds, website parity, static DADL build artifact) and a Pages deployment
workflow for the generated static site.

## What Changes

- Add root script `website:build:dadl` building `examples/website/dadl.yaml` to
  `dist-site/` (ignored build artifact).
- Add `.github/workflows/ci.yml`: Rust fmt/clippy/tests with PostgreSQL 16 service;
  frontend pnpm install/tests/builds for web-runtime, studio, website; `website:parity`;
  static website build + artifact upload.
- Add `.github/workflows/website-pages.yml`: build static DADL site and deploy to
  GitHub Pages via configure/upload/deploy Pages actions (noting root/custom-domain
  requirement for absolute `/docs` paths).
- Update docs/roadmap/README; validate local `website:build:dadl` output.

## Capabilities

- `dadl-website` (added): website CI/static deployment workflow.

## Assumptions

- CI runs on ubuntu-latest with stable Rust and Node 22/pnpm 10.34.9; PostgreSQL
  service maps 5432 and supplies `DADL_TEST_DATABASE_URL`.
- Pages workflow expects the site at domain root (custom domain or `<user>.github.io`
  root repo) because generated links are absolute (`/docs`, `/assets`); docs document
  the caveat.
- Browser E2E suite remains a follow-up; CI covers component/unit/parity tests and
  static model build.
