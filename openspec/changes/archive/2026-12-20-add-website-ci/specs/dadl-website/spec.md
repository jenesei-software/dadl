## ADDED Requirements

### Requirement: Website CI and static deployment workflow

The repository SHALL provide a root `website:build:dadl` script producing the static
declarative website into `dist-site/`, and GitHub Actions workflows that run Rust
fmt/clippy/tests with a PostgreSQL service, frontend tests/builds for web-runtime,
studio, and website, `website:parity`, build the static website artifact, and provide
a manual/main GitHub Pages deployment workflow.

#### Scenario: Local static website build script works

- **WHEN** `pnpm website:build:dadl` runs
- **THEN** `dist-site/index.html`, docs pages, CSS, and wordmark assets are emitted

#### Scenario: CI validates the full workspace and website

- **WHEN** `.github/workflows/ci.yml` runs on push/PR
- **THEN** Rust checks/tests use PostgreSQL service, frontend tests/builds and parity pass, and `dist-site` is uploaded as an artifact; Pages workflow builds and deploys that directory
