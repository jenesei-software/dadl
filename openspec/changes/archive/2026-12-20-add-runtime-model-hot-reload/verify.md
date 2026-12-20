# Specification verification

Status: CURRENT

Cycle: 1

Implementation scope: crates/dadl-runtime/src/{runtime,api,access,main}.rs, crates/dadl-runtime/tests/runtime_api.rs, crates/dadl-cli/src/main.rs, docs/{runtime,studio,roadmap}.md

Planning fingerprint: `sha256:0e8f84ba2045af52080c7d653c96a3f9c033b9b18de3cafb1cf24e5cf43ec977`

Implementation fingerprint: `sha256:b98055f6cdbded27508dfdc50fb5e6f1ad00fe7b0e315b7efa3c09343bad73b5`

## Acceptance criteria

- [x] Runtime model/computed stored as RwLock<Arc> snapshots; `reload_model` skips identical canonical content, bumps version active+1, applies schema plan with stored options, rebuilds computed, swaps atomically; errors retain previous state - evidence: `runtime_hot_reloads_model_and_computed_fields` asserts version 2/computed `One!`, identical returns false, destructive schema reload errors and version/computed remain 2/`One!`.
- [x] Watcher task polls configured model file with weak runtime ref, ignores unchanged/invalid content, reloads valid changes - evidence: `runtime_watcher_hot_reloads_changed_model_file` rewrites temp file and polls API/model+record until version 2 and computed `Watch!` (~1s).
- [x] CLI flags `--watch-model`/`--watch-model-interval-seconds` and `dadl dev --watch` wired; docs/roadmap updated - evidence: main.rs/cli changes compile/clippy; docs runtime flags/hot reload, studio dev watch, roadmap X-02 complete.

## OpenSpec scenarios

### dadl-runtime-api

- [x] Runtime model hot reload / Reload updates model and computed behavior - evidence: runtime_api hot reload test passed.
- [x] Model file watcher / Editing model file hot reloads runtime - evidence: watcher test passed with 1s interval.

## Checks

- `cargo fmt --all -- --check`: passed
- `cargo clippy --workspace --all-targets -- -D warnings`: passed
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`: passed all targets
- `pnpm --dir apps/web-runtime test`: 10 passed; build passed
- `pnpm --dir apps/website test`: 13 passed; build passed
- OpenSpec strict validate/archive, `check-change-size`, `sdd-state check`: passed

## Specification deviations

- Watcher uses standard analyzer registry (external `--plugin-dir` packages not loaded by runtime watcher); polling interval default 1s; model reload requires configured destructive/backfill options for incompatible schemas.

## Residual gaps

- External plugin directory reload/hot plugin lifecycle remains optional future extension.
