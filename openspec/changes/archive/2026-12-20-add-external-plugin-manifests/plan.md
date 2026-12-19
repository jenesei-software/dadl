# Plan

## Approach

1. **Kernel manifest metadata/lock** (`crates/dadl-kernel/src/lib.rs`):
   - add `PluginPermissions` + serde defaults/deserialization on manifest/capabilities,
     `entry`, `integrity`;
   - extend `ResolvedPlugin` and lock lines/final hash with canonical permissions and
     integrity.
2. **External loader** (`crates/dadl-kernel/src/external.rs`, exported):
   - `ExternalPluginPackage { manifest, manifest_path, wasm_path, wasm_bytes }`;
   - `load_external_plugin_manifest`, `load_external_plugin_dir`;
   - validate keys/types/permissions/entry path/artifact hash with diagnostics.
3. **CLI `--plugin-dir`** (`crates/dadl-cli/src/main.rs`):
   - global repeatable flag; build registry helper loads external dirs; pass registry to
     `check_path`/build/plugins/inspect/graph/eval/dev;
   - print permissions/integrity in plugin listing.
4. **Tests/docs**: kernel tests, CLI integration test (temp manifest/wasm bytes),
   docs `plugins.md`/`devtools.md`.

## Affected files

- `crates/dadl-kernel/src/lib.rs`, `crates/dadl-kernel/src/external.rs` (new)
- `crates/dadl-cli/src/main.rs`, `crates/dadl-cli/tests/plugins_cli.rs`
- `docs/plugins.md`, `docs/devtools.md`, `README.md`

## Documentation impact

- `docs/plugins.md`: external manifest format, permissions, integrity, `--plugin-dir`.
- `docs/devtools.md`: global `--plugin-dir` usage on plugin-aware commands.
- `README.md`: mention external plugin directories if plugin CLI docs listed.

## Decisions and alternatives

- Manifest JSON reuse flattened shape; explicit loader validation for safety.
- Require both entry and integrity for external packages; manifest-only external
  packages not allowed (prevents unverified executable descriptors).
- Register manifest-only hooks for this slice; WASM execution added next.

## Compatibility, risks, rollback

- Standard manifest JSON output gains optional fields only when set; standard lock
  hashes unchanged.
- Risk: Windows/Unix path parsing; use split('/') validation and `Path::join`.
- Rollback: remove loader/fields/flag/tests/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/website test` / build (unchanged sanity)
- OpenSpec/SDD checks
