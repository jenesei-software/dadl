# Tasks

## 1. Implementation

- [x] 1.1 Add history CSV export/invalid format handling and runtime test; verification: `cargo test -p dadl-runtime --test runtime_api workflow_guards_and_audit_history` passes.

## 2. Documentation

- [x] 2.1 Update `docs/runtime.md`, `docs/roadmap.md`; verification: docs match endpoint behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website/web tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
