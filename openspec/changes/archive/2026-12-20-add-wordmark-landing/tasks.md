# Tasks

## 1. Implementation

- [x] 1.1 Add kernel component render hook/types/registry dispatch; verification: kernel tests + compile.
- [x] 1.2 Extend site node schema/build for component nodes + plugin renderer dispatch/assets/head with pre-write validation; verification: site tests pass.
- [x] 1.3 Create `dadl-plugin-wordmark` crate with validation/renderer/assets (ported CSS/JS) and tests; verification: `cargo test -p dadl-plugin-wordmark` passes.
- [x] 1.4 Wire wordmark plugin into `@dadl/preset-site`, standard registry, CLI build; update plugin listing/preset tests; verification: standard/plugins_cli/site tests pass.
- [x] 1.5 Add `examples/website/dadl.yaml`, build/parity CLI+analyzer tests, and update docs; verification: workspace tests + website tests/build pass.

## 2. Documentation

- [x] 2.1 Write `docs/wordmark-plugin.md` and update site/docs-plugin/plugins/language/devtools/roadmap/README; verification: docs match plugin/example behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website model build smoke, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
