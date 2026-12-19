# Tasks

## 1. Implementation

- [x] 1.1 Create `dadl-kernel` crate with manifests/registry/declarations/resolution/lock hash/diagnostics and unit tests; verification: `cargo test -p dadl-kernel` passes.
- [x] 1.2 Integrate kernel into analyzer (`plugins` parsing/capability gating/bare envelope/CheckResult fields/diagnostic codes) and add analyzer kernel tests; verification: `cargo test -p dadl-analyzer` passes.
- [x] 1.3 Migrate examples/templates/inline test models to explicit `plugins: ["@dadl/preset-app"]` and update tests affected by capability gating; verification: workspace tests pass.
- [x] 1.4 Add `dadl plugins` CLI command (registry list, model resolution/lock hash, human/json, error handling) and CLI tests; verification: CLI plugin tests pass.
- [x] 1.5 Update docs (`plugins`, `language`, `devtools`, `roadmap`, README) and website docs build/test; verification: website tests/build pass.

## 2. Documentation

- [x] 2.1 Update documentation files listed in plan.md with kernel manifest syntax/preset/gating/CLI and roadmap status; verification: docs match analyzer/kernel behavior and tests.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, website tests/build, and CLI plugin smoke commands; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after writing verify.md; verification: all pass.
