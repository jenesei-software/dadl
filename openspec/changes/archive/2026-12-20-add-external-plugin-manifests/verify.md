# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-kernel/src/lib.rs, crates/dadl-kernel/src/external.rs, crates/dadl-cli/src/main.rs, crates/dadl-cli/tests/plugins_cli.rs, docs/plugins.md, docs/devtools.md, README.md

Planning fingerprint: `sha256:9fafc216f3b37bd776aa70f42e6085875bccf5c41176f83d15466484a149e39f`

Implementation fingerprint: `sha256:d98775c502f66eb882bf36f624707ad704afc7060f30bbfa659fa9cf73b9804a`

## Acceptance criteria

- [x] External manifests load from `--plugin-dir`, validate permissions/entry/integrity, verify SHA-256 artifact, and add canonical permissions/integrity to resolved metadata and lock lines/hash - evidence: kernel `loads_external_manifest_and_checks_integrity`, `rejects_tampered_artifact_and_invalid_manifest_fields`, `loads_directory_in_sorted_order_and_reports_missing_dir`; CLI external plugins test asserts listing/resolved fields/lock hash.
- [x] Invalid/tampered/unknown/unsafe external manifests fail `DADL_INVALID_PLUGIN` at path-scoped external paths and CLI exits non-zero before work - evidence: kernel tamper/invalid/unsafe tests; CLI tampered artifact test asserts exit 1 with `external.plugin.json.integrity`.
- [x] Global repeatable `--plugin-dir` integrates external manifests with check/build/plugins/inspect/graph/eval/dev plugin-aware commands - evidence: CLI registry helper used by all commands; CLI test runs `plugins --plugin-dir`, `check --plugin-dir`, `plugins --model --plugin-dir`.
- [x] Tests/docs updated; fmt/clippy/workspace tests/website tests/build/OpenSpec checks pass - evidence: checks below.

## OpenSpec scenarios

### dadl-plugin-kernel

- [x] External plugin manifests, permissions, and integrity / External plugin package loads and resolves - evidence: kernel load/lock test and CLI `plugins_loads_external_manifest_directory_and_reports_integrity`.
- [x] External plugin manifests, permissions, and integrity / Invalid or tampered external package rejected - evidence: kernel invalid/tamper/unsafe tests and CLI tampered artifact diagnostic test.
- [x] Plugin metadata CLI / List plugins and resolve model lock - evidence: existing `plugins_lists_registry_in_human_and_json` and `plugins_resolves_model_and_emits_lock_hash` pass.
- [x] Plugin metadata CLI / External plugin directory is listed and validated - evidence: CLI external test asserts external plugin in listing/resolved model and tampered failure.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets (kernel 10, plugins_cli 4, plus workspace suites)
- `pnpm --dir apps/website test`: 13 passed
- `pnpm --dir apps/website build`: passed
- `node scripts/check-change-size.mjs`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate add-external-plugin-manifests --type change --strict --no-interactive`: passed
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`: passed after archive
- `node scripts/sdd-state.mjs check`: passed after fingerprints/tasks

## Specification deviations

- None. External manifests register as manifest-only plugins until the WASM host slice executes artifacts; artifacts are still required and integrity-verified at load time.

## Residual gaps

- WASM execution and permission enforcement/imports are implemented in the follow-up `add-wasm-plugin-runtime` slice.
