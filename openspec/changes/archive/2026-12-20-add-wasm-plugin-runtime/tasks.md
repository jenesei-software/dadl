# Tasks

## 1. Implementation

- [x] 1.1 Add `dadl-plugin-wasm` crate with WASM module validation, JSON ABI invocation, limits/errors, validate/render hooks, permission-gated env/fs host imports, and tests; verification: `cargo test -p dadl-plugin-wasm` passes.
- [x] 1.2 Wire CLI external plugin loading to register/run `WasmPlugin` and add CLI integration test; verification: `cargo test -p dadl-cli --test plugins_cli` passes.

## 2. Documentation

- [x] 2.1 Update `docs/plugins.md`, `docs/devtools.md`, `README.md` for WASM ABI, limits, host imports/permissions; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
