# Tasks

## 1. Implementation

- [x] 1.1 Create `dadl-standard-plugins` crate with standard plugin modules/manifests/preset/registry and unit tests; verification: `cargo test -p dadl-standard-plugins` passes.
- [x] 1.2 Remove standard registry/manifests from `dadl-kernel` and update kernel tests to custom manifests; verification: `cargo test -p dadl-kernel` passes and kernel has no standard ids.
- [x] 1.3 Update analyzer/CLI consumers to use `dadl-standard-plugins::standard_registry()` and ensure no `PluginRegistry::standard` references remain; verification: analyzer/CLI/workspace tests pass.
- [x] 1.4 Update `docs/plugins.md`, `docs/roadmap.md`, `README.md` (and cross-references); verification: docs match package boundary/status and website tests/build pass.

## 2. Documentation

- [x] 2.1 Update documentation files named in plan.md; verification: docs/roadmap reflect extracted standard package and remaining incremental feature extraction.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, CLI plugins smoke, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
