# Plan

## Approach

1. **New `dadl-standard-plugins` crate**:
   - workspace member/dependency; Cargo deps `dadl-kernel`.
   - `src/lib.rs` with modules `data_core`, `permissions`, `workflows`, `views`,
     `presets`: constants for plugin ids + `manifest()` constructors preserving exact
     ids/versions/`^0.1`/descriptions/sections/includes/requires.
   - `standard_manifests() -> Vec<PluginManifest>`, `standard_registry() ->
     PluginRegistry` registering all five in standard order; unit tests for list,
     preset resolution/lock determinism, empty-kernel rejection, custom registry.
2. **Kernel cleanup**:
   - remove `PluginRegistry::standard()` and embedded standard manifests from
     `crates/dadl-kernel/src/lib.rs`.
   - update kernel tests to register local custom manifests (`TestCore`, `TestPreset`,
     etc.) with includes/requires/versions/config/cycles; assert empty registry unknown
     plugin; keep resolution/lock/cycle tests.
3. **Consumers**:
   - add `dadl-standard-plugins` dep to `dadl-analyzer`; replace
     `PluginRegistry::standard()` in `check_document` with
     `dadl_standard_plugins::standard_registry()`.
   - add dep to `dadl-cli`; replace registry construction in `run_plugins`.
   - verify no remaining `PluginRegistry::standard` references.
4. **Docs/roadmap/tests**:
   - update `docs/plugins.md` (kernel now empty; standard package extracted; remaining
     implementation extraction), `docs/language.md`/`docs/devtools.md` if references,
     `docs/roadmap.md` P-03 status.
   - run workspace tests + CLI tests; website test/build; OpenSpec/SDD checks.

## Affected files and modules

- `Cargo.toml`, `Cargo.lock`
- `crates/dadl-standard-plugins/**` (new)
- `crates/dadl-kernel/src/lib.rs` (and tests)
- `crates/dadl-analyzer/Cargo.toml`, `src/lib.rs`
- `crates/dadl-cli/Cargo.toml`, `src/main.rs`
- `docs/plugins.md`, `docs/roadmap.md` (and README/docs list if needed)

## Documentation impact

- `docs/plugins.md`: kernel is empty-by-default; `dadl-standard-plugins` owns standard descriptors/preset; feature implementation extraction remains incremental.
- `docs/roadmap.md`: P-03 progress/status and next site plugin steps.
- `README.md`: mention standard plugins package if docs list/architecture references need update.

## Decisions and alternatives

- Separate `dadl-standard-plugins` depends only on kernel → clean boundary; analyzer/CLI
  opt into standard package explicitly; custom registries remain possible.
- Preserve identical plugin ids/versions/order → existing models/CLI lock hashes remain
  stable and tests unchanged.
- Kernel tests use custom manifests → proves kernel contains no implicit standard data.

## Compatibility, risks, and rollback

- **Compatibility:** public kernel `PluginRegistry::standard()` removed (breaking for
  external library callers of that new API); in-repo consumers updated. Analyzer
  `check_document` signature/behavior unchanged.
- **Risk: test references to `PluginRegistry::standard` missed** → `rg` search and
  compiler/tests.
- **Rollback:** restore `standard()` in kernel, remove standard crate, revert docs/deps.

## Open assumptions

- `clarify.md` scope: metadata/preset extraction only; feature implementation files stay
  in existing crates for now.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`
- `cargo run -p dadl-cli -- plugins --model examples/issue-tracker/dadl.yaml --format json`
- `pnpm --dir apps/website test` and `build`
- `node scripts/check-change-size.mjs`, strict OpenSpec validation,
  `node scripts/sdd-state.mjs check` after `verify.md`
