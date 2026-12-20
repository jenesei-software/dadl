# Tasks

## 1. Implementation

- [x] 1.1 Add providers metadata, model plugin snapshot fields/literals, and standard runtime/storage/web manifests; verification: kernel/standard/analyzer/model tests pass.
- [x] 1.2 Add adapter provider ids and runtime capability gating with runtime test; verification: missing plugin startup rejected, preset-app succeeds, workspace tests pass.

## 2. Documentation

- [x] 2.1 Update `docs/plugins.md`, `docs/runtime.md`, `docs/roadmap.md`; verification: docs match catalog/gating.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md/fingerprints; verification: all pass.
