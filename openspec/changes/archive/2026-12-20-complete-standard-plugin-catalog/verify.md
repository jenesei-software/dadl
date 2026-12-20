# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-kernel/src/lib.rs, crates/dadl-model/src/lib.rs, crates/dadl-standard-plugins/src/lib.rs, crates/dadl-analyzer/src/lib.rs, crates/dadl-data/src/{port,memory}.rs, crates/dadl-data-postgres/src/storage.rs, crates/dadl-runtime/src/runtime.rs, crates/dadl-runtime/tests/runtime_api.rs, crates/dadl-cli/src/main.rs, crates/dadl-cli/tests/plugins_cli.rs, crates/dadl-data/**, crates/dadl-data-postgres/tests/**, docs/{plugins,runtime,roadmap}.md

Planning fingerprint: `sha256:f50a326b9a94d0a42c1368c629081bac1bae6fc04b536379d79cc174063ee174`

Implementation fingerprint: `sha256:fa866ea503ac472daa303f82cb56b05f8b2fa35f1db84ecc3eb5331704a20fae`

## Acceptance criteria

- [x] PluginCapabilities providers metadata + manifest builder; ApplicationModel plugins/plugin_lock persisted by analyzer and canonical JSON omits when absent - evidence: standard plugin tests check providers; analyzer 42 tests pass incl. model.plugins/lock assertions; model literals updated and workspace tests pass.
- [x] Standard catalog adds storage-memory, storage-postgres, runtime-http, web-runtime; preset-app includes all eight; registry/CLI manifests list updated - evidence: standard tests and plugins_cli tests pass; CLI human/JSON output includes providers and 14 manifests (15 with external).
- [x] StoragePort provider_ids (memory/postgres) and runtime capability gating rejects missing plugins/config errors while preset-app models start - evidence: `runtime_requires_enabled_plugin_capabilities` asserts data-core-only missing runtime-http and runtime-http-only missing storage-memory; full workspace tests pass.
- [x] Docs/roadmap updated - evidence: docs/plugins.md standard table/providers/runtime gating; docs/runtime.md startup plugin gate; docs/roadmap.md P-03 complete.

## OpenSpec scenarios

### dadl-plugin-kernel

- [x] Provider capability metadata and model plugin snapshot / Model records resolved plugins and lock - evidence: standard/analyzer tests and CLI JSON manifest/resolution checks.

### dadl-standard-plugins

- [x] Complete standard runtime plugin catalog / Standard catalog resolves complete preset - evidence: standard tests manifest order/providers and deterministic preset IDs/lock.

### dadl-runtime-api

- [x] Runtime plugin capability gating / Missing runtime/storage plugin rejected - evidence: runtime_api test passes.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test`: 10 passed; build passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate complete-standard-plugin-catalog --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after archive

## Specification deviations

- Runtime/storage implementation code remains in the existing Rust crates (static in-repo plugin tier); catalog manifests, model plugin snapshot/lock, provider ids, and runtime capability gating are complete. Bare feature-free models skip feature-plugin gating for adapter-level tests.

## Residual gaps

- Physical crate/file split of runtime/storage implementations into plugin crates remains optional future layout refactor; external JS/TS UI plugin host, process plugins, network host imports remain follow-ups.
