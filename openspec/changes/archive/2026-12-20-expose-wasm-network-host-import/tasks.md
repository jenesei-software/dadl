# Tasks

## 1. Implementation

- [x] 1.1 Add permission-gated dadl.http_get host import with local HTTP allowed/denied tests; verification: plugin-wasm tests pass and denied host has 0 connections.

## 2. Documentation

- [x] 2.1 Update `docs/plugin-authoring.md`, `docs/plugins.md`, `docs/roadmap.md`; verification: docs match host import contract.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, web/website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md/fingerprints; verification: all pass.
