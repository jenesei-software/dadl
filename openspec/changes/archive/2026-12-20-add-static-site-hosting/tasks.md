# Tasks

## 1. Implementation

- [x] 1.1 Add optional `site.not_found` validation and `404.html` rendering/reporting in site plugin; verification: `cargo test -p dadl-plugin-site` passes.
- [x] 1.2 Add runtime `404.html` not-found fallback while preserving SPA fallback/API precedence; verification: `cargo test -p dadl-runtime --test web_hosting` passes.
- [x] 1.3 Add styled not-found page/script to `examples/website/dadl.yaml` and CLI assertions for `404.html`/assets; verification: `cargo test -p dadl-cli --test site_build_cli` passes.

## 2. Documentation

- [x] 2.1 Update `docs/site.md`, `docs/devtools.md`, `docs/runtime.md`, `docs/wordmark-plugin.md`, `docs/roadmap.md`, `README.md` for `not_found`/404 hosting; verification: docs match behavior.

## 3. Verification

- [x] 3.1 Run fmt, clippy, workspace tests with PostgreSQL env, example build smoke, website tests/build; verification: all pass.
- [x] 3.2 Run check-change-size, strict OpenSpec validation, and sdd-state check after verify.md; verification: all pass.
