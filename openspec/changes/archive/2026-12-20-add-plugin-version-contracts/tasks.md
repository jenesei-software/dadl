# Tasks

## 1. Implementation

- [x] 1.1 Add centralized `PLATFORM_VERSION`/`KERNEL_VERSION`/`MANIFEST_SCHEMA_VERSION`/`HOST_ABI_VERSION` constants and requirement helpers in `crates/dadl-kernel/src/lib.rs`; extend `PluginManifest` with `manifest_version`/`abi`, `standard` builder and platform/ABI defaults; add registration validation; verification: kernel tests assert constants, invalid schema/ABI registration failures.
- [x] 1.2 Introduce `PluginDependency { id, version? }` with legacy string serde compatibility plus `{id, version}` objects, builder helpers (`with_platform_requires/includes`, versioned helpers), validation of dependency requirements, and transitive constraint resolution/conflict diagnostics in `resolve_one`; verification: kernel tests cover versioned dependencies/conflicts and invalid dependency requirements.
- [x] 1.3 Update external manifest loading (`external.rs`) for explicit `manifest_version`/`abi` contract fields, ABI/schema validation, dependency object validation, and allowed keys; update external/WASM test fixtures; verification: external tests validate valid packages and reject invalid schema/ABI/dependency requirements.
- [x] 1.4 Migrate standard plugin manifests (standard-plugins/site/docs/wordmark) to centralized platform version/requirement helpers and versioned platform dependencies; update CLI plugin summary printing and tests for dependency representation; verification: `cargo test` for kernel/plugins/CLI passes.
- [x] 1.5 Update plugin scaffold (`dadl-devtools`) manifest generation to emit platform version/dadl/manifest_version/abi and add scaffold test assertions; verification: devtools/scaffold and CLI plugin tests pass.
- [x] 1.6 Update `docs/backlog.json` P-09 status to done, regenerate roadmap pages, and update bilingual plugin/authoring docs for version contracts; verification: `node scripts/backlog.mjs check`, docs/website parity.

## 2. Documentation

- [x] 2.1 Update `docs/en-US/plugins.md`, `docs/ru-RU/plugins.md` with platform constants, manifest schema/ABI, versioned dependency syntax/conflicts.
- [x] 2.2 Update `docs/en-US/plugin-authoring.md`, `docs/ru-RU/plugin-authoring.md` manifest fields/examples and scaffold version contract.
- [x] 2.3 Update `docs/backlog.json` P-09 status and regenerate EN/RU roadmap pages.

## 3. Verification

- [x] 3.1 Run `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` with PostgreSQL, `node scripts/backlog.mjs check`, `node --test scripts/backlog.test.mjs`, website tests/parity if docs changed; verification: all pass.
- [x] 3.2 Run `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`, `node scripts/sdd-state.mjs check`, and `node scripts/check-change-size.mjs`; verification: all pass.
