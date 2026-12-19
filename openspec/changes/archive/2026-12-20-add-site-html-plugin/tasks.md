# Tasks

## 1. Implementation

- [x] 1.1 Add kernel `Plugin` validation hook/registry plugin storage and analyzer invocation; verification: kernel/analyzer tests pass.
- [x] 1.2 Create `dadl-plugin-site` crate with html/site/preset-site manifests, site parser/validator, HTML static builder and unit tests; verification: `cargo test -p dadl-plugin-site` passes.
- [x] 1.3 Register site plugins in `dadl-standard-plugins` and update standard/CLI plugin listing tests; verification: standard-plugins/CLI plugins tests pass.
- [x] 1.4 Add `dadl build` CLI command, report output and error handling with tests; verification: CLI build tests pass.
- [x] 1.5 Add site integration tests (valid/invalid site model validation, build escaping/assets/traversal) and update docs (`docs/site.md`, plugins/language/devtools/roadmap/README); verification: workspace tests + website tests/build pass.

## 2. Documentation

- [x] 2.1 Write/update all documentation files listed in plan.md; verification: docs match schema/CLI behavior and website docs build/test pass.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, CLI build/plugins smoke, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
