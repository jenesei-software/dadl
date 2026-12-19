# Plan

## Approach

1. **New `dadl-kernel` crate**:
   - workspace deps: `semver = "1"`; crate deps `dadl-model`, `dadl-parser`,
     `semver`, `sha2`, `serde_json`; add to workspace members/dependencies.
   - types: `KERNEL_VERSION`, `PluginCapabilities { sections: Vec<String> }` (plus
     optional components/commands collections? keep minimal sections + reserved generic
     lists), `PluginManifest { id, version, dadl, description, sections, includes,
     requires }`, `PluginDeclaration { id, version: Option<String>, config: Option<Value> }`,
     `ResolvedPlugin { id, version, description, sections, config, included_by? }`,
     `ResolvedPlugins { plugins, lock_hash, lock_lines }` with `section_providers()`.
   - `PluginRegistry`: `new()` empty, `standard()` adds standard manifests, `register`,
     `manifests()`, `resolve_raw(root: &RawValue) -> KernelResolution { resolved, diagnostics }`,
     `resolve_root(root)` parsing envelope diagnostics for version? Kernel only owns
     `plugins` section parse; diagnostics use `dadl_model::Diagnostic::error`.
   - parse `plugins`: absent -> empty resolved; non-sequence -> `DADL_INVALID_PLUGIN`;
     entries string/mapping validation (allowed keys `id`,`version`,`config`; config
     converted to canonical JSON with sorted object keys); duplicate declarations
     invalid; unknown id `DADL_UNKNOWN_PLUGIN`; version req/declaration mismatch or
     incompatible manifest-kernel `DADL_INVALID_PLUGIN`; DFS expansion includes/requires
     with cycle/missing dependency diagnostics; topological order; lock lines/hash
     `sha256:<hex>`.
   - unit tests for standard registry, preset expansion/lock determinism, malformed/
     unknown/duplicate/version mismatch/cycle diagnostics, custom registry register.
2. **Analyzer integration**:
   - add `dadl-kernel` dependency.
   - `CheckResult` gains `plugins: Vec<String>`, `plugin_lock: Option<String>`.
   - `check_document` calls `check_document_with_registry(source, format,
     &PluginRegistry::standard())`; expose `check_document_with_registry`.
   - `analyze_root(root, registry)`: call registry.resolve_raw; merge diagnostics; build
     enabled section map; root key loop accepts envelope keys and enabled sections,
     emits `DADL_MISSING_CAPABILITY` at section path naming providers/preset for known
     unenabled sections, `DADL_UNKNOWN_PROPERTY` otherwise; conditionally validate
     entities (enabled provider or key present) else empty map; keep other validators;
     return resolved plugin ids/lock hash.
   - update analyzer tests: local `check_document` helper injecting
     `plugins: ["@dadl/preset-app"]` for YAML/JSON unless already present; add strict
     kernel tests using `super::check_document` for bare envelope, missing capability,
     explicit data-core plugin, preset, unknown/invalid plugin diagnostics.
3. **CLI plugins command**:
   - add `dadl-kernel` dependency; add `Commands::Plugins { model: Option<PathBuf>,
     format: OutputFormat }`.
   - human/JSON registry listing; with `--model` parse file via `parse_document` and
     resolve via standard registry; emit resolved plugin ids/versions + lock_hash (JSON
     object with `plugins`, `lock_hash`), error diagnostics non-zero.
   - tests for list/resolve/lock determinism/unknown plugin failure.
4. **Fixtures/migration**:
   - add `plugins: ["@dadl/preset-app"]` to `examples/*/dadl.yaml|json`,
     `templates/*/dadl.yaml`; update runtime/CLI/devtools inline models in tests via
     scripted insertion after `version: 1` (YAML) and `"version": 1,` (JSON) where
     missing; check `dev_api`/`security_api` check endpoint model sources; adjust any
     tests expecting exact output (plugins command aside).
   - update `docs/plugins.md` status/kernel implemented details; `docs/language.md`
     root/plugins section and minimal examples; `docs/devtools.md` plugins command;
     `docs/roadmap.md` mark P-01/P-02 progress; README mention plugins command/preset.
5. **Verification**:
   - cargo fmt/clippy/workspace tests with PostgreSQL env; website tests/build;
     OpenSpec/SDD checks; verify.md fingerprints.

## Affected files and modules

- `Cargo.toml`, `Cargo.lock`
- `crates/dadl-kernel/**` (new)
- `crates/dadl-analyzer/Cargo.toml`, `src/lib.rs`
- `crates/dadl-cli/Cargo.toml`, `src/main.rs`, tests
- `crates/dadl-runtime/tests/**`, `crates/dadl-cli/tests/**`
- `examples/**/dadl.yaml`, `examples/**/dadl.json`, `templates/**/dadl.yaml`
- `docs/plugins.md`, `docs/language.md`, `docs/devtools.md`, `docs/roadmap.md`, `README.md`

## Documentation impact

- `docs/plugins.md`: mark kernel slice implemented, document manifest/declaration/resolution/lock/CLI commands and remaining extraction/site work.
- `docs/language.md`: root envelope `plugins`, preset-app examples, capability-gating rules.
- `docs/devtools.md`: `dadl plugins` command usage/output.
- `docs/roadmap.md`: mark P-01/P-02 delivered; note plugin extraction next.
- `README.md`: mention plugin manifest/preset and `dadl plugins`.

## Decisions and alternatives

- Explicit `plugins` with `@dadl/preset-app` migration → honors default-nothing kernel
  while keeping existing app functionality via explicit preset; avoids implicit built-ins.
- Standard descriptors in kernel crate now → establishes real capability resolution and
  fixtures without a huge crate extraction; P-03 can move implementations behind plugin
  crates without changing model syntax.
- Semver `VersionReq` + kernel compatibility check → concrete version/rollback contract
  and deterministic lock metadata; dependency is small.
- CheckResult exposes resolved ids+lock but ApplicationModel canonical JSON unchanged →
  avoids touching data adapter model literals/canonical hashes in this slice.
- Keep validating sections even when provider missing → preserves existing detailed
  diagnostics while model remains invalid due missing capability.

## Compatibility, risks, and rollback

- **Compatibility:** existing models now need explicit `plugins` declaration/preset;
  all repository examples/templates/tests migrated. Unknown root property diagnostics
  preserved; section validators unchanged.
- **Risk: test fixture migration misses inline model or invalid test expectations** →
  scripted insertion plus full workspace tests; analyzer tests helper; fix remaining
  failures individually.
- **Risk: kernel diagnostics sorting/order** → sort diagnostics via analyzer existing
  `sort_diagnostics`; paths deterministic; lock hash canonical.
- **Risk: version parsing semver** → add `semver` workspace dep and tests for invalid/
  mismatched requirements.
- **Rollback:** remove kernel crate/plugins command/CheckResult fields; revert analyzer
  gating and fixtures/docs; no data/schema migrations.

## Open assumptions

- `clarify.md` decisions apply; runtime/UI plugin extraction and external loading remain
  follow-ups.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=postgres://postgres:postgres@localhost:55432/dadl_test cargo test --workspace`
- `cargo run -p dadl-cli -- plugins` and `plugins --model examples/issue-tracker/dadl.yaml --format json`
- `pnpm --dir apps/website test` and `pnpm --dir apps/website build`
- `node scripts/check-change-size.mjs`
- `npx --yes @fission-ai/openspec@1.15.0 validate --all --strict --no-interactive`
- `node scripts/sdd-state.mjs check` after writing `verify.md`
