# Tasks

## 1. Implementation

- [x] 1.1 Add `website:build:dadl` script, `dist-site` ignore, and GitHub CI/Pages workflows; verification: local `pnpm website:build:dadl` produces expected `dist-site` output.

## 2. Documentation

- [x] 2.1 Update `README.md`, `docs/roadmap.md` for CI/static deploy workflow; verification: docs match scripts/workflows.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build/parity and local static build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
