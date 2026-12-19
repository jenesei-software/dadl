# Tasks

## 1. Implementation

- [x] 1.1 Add permission/entry/integrity manifest metadata, lock lines/hash, and external manifest loader/integrity validation in kernel; verification: `cargo test -p dadl-kernel` passes.
- [x] 1.2 Add global `--plugin-dir` CLI registry loading/printing and apply to plugin-aware commands; verification: `cargo test -p dadl-cli --test plugins_cli` passes.

## 2. Documentation

- [x] 2.1 Update `docs/plugins.md`, `docs/devtools.md`, `README.md` for external manifests/permissions/integrity/`--plugin-dir`; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
