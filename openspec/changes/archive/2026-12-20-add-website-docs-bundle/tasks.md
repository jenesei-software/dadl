# Tasks

## 1. Implementation

- [x] 1.1 Add `docs.source_root` schema validation/build resolution and docs plugin tests; verification: `cargo test -p dadl-plugin-docs` passes.
- [x] 1.2 Update `examples/website/dadl.yaml` to repository docs via `source_root: ../..`, remove local placeholder docs, and update CLI website build assertions for all repository docs pages; verification: `cargo test -p dadl-cli --test site_build_cli` passes.

## 2. Documentation

- [x] 2.1 Update `docs/docs-plugin.md`, `docs/wordmark-plugin.md`, `docs/site.md`, `docs/language.md`, `docs/roadmap.md`, `README.md`; verification: docs match source_root/example behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, example build smoke, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
