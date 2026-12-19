# Tasks

## 1. Implementation

- [x] 1.1 Create `dadl-plugin-docs` crate with manifest/hook, docs schema validation, source resolution, markdown+HTML docs rendering/CSS and unit tests; verification: `cargo test -p dadl-plugin-docs` passes.
- [x] 1.2 Integrate docs plugin into `@dadl/preset-site` and `dadl-standard-plugins` registry; update plugin listing/preset resolution tests; verification: standard-plugins/plugins_cli tests pass.
- [x] 1.3 Wire docs build into `dadl build` (merged report, diagnostics/no partial docs output) with CLI build tests and analyzer docs hook test; verification: CLI/analyzer tests pass.
- [x] 1.4 Update docs/site/plugins/language/devtools/roadmap/README and website tests/build; verification: website tests/build pass and docs match behavior.

## 2. Documentation

- [x] 2.1 Write `docs/docs-plugin.md` and update all docs listed in plan.md; verification: docs match docs plugin behavior/preset/build report.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, CLI plugins/build smoke, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
