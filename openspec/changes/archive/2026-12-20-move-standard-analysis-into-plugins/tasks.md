# Tasks

## 1. Implementation

- [x] 1.1 Add analyzer-support crate, kernel hooks, and standard plugin section implementations; verification: analyzer/standard/kernel tests pass with identical diagnostics/model.
- [x] 1.2 Add regression test for disabled capability hooks and custom plugin contribution; verification: tests pass.

## 2. Documentation

- [x] 2.1 Update `docs/plugins.md`, `docs/roadmap.md`; verification: docs match migration state.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md/fingerprints; verification: all pass.
