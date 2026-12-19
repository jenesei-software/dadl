# Tasks

## 1. Implementation

- [x] 1.1 Add `apps/website/src/parity.test.tsx` comparing generated docs pages/sidebar/TOC/links and landing/404 DOM/head/CSS against website/prototype sources; verification: `pnpm --dir apps/website parity` passes.
- [x] 1.2 Fix setext heading extraction parity in docs plugin and website `docs.ts`; verification: parity test and unit assertions pass.
- [x] 1.3 Add `apps/website` `parity` script and root `website:parity` script; verification: focused command runs.

## 2. Documentation

- [x] 2.1 Update `README.md`, `docs/roadmap.md`, `docs/wordmark-plugin.md`; verification: docs mention harness/commands.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests (incl. parity) and build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
