# Plan

## Approach

1. **Devtools scaffold module** (`crates/dadl-devtools/src/plugin_scaffold.rs`):
   - workspace/devtools deps `dadl-kernel`, `wat`;
   - build WAT containing validate/render static JSON responses and packed i64 returns;
   - compile WAT, compute `sha256_integrity`, produce manifest/model/README files;
   - `write_plugin_scaffold` refuses existing target files; `build_plugin_wat` compiles
     `plugin.wat`, writes manifest entry artifact, updates integrity safely.
2. **CLI** (`crates/dadl-cli/src/main.rs`):
   - add `dadl plugin init`/`dadl plugin build` subcommands and handlers with errors
     exiting 1;
   - reuse devtools APIs.
3. **Docs**:
   - add `docs/plugin-authoring.md` (manifest, permissions, integrity, ABI, host
     imports/limits, WAT/Rust workflow, CLI scaffold/build/check/build-site, in-repo
     Rust plugin path, diagnostics/troubleshooting);
   - update `docs/plugins.md`, `docs/devtools.md`, `README.md`, `docs/roadmap.md`.
4. **Tests**:
   - devtools scaffold unit tests;
   - CLI test for full scaffold -> plugins -> check -> build -> tamper/rebuild ->
     overwrite/errors.

## Affected files

- `Cargo.toml` (if wat already workspace dep no change), `crates/dadl-devtools/Cargo.toml`,
  `crates/dadl-devtools/src/lib.rs`, `crates/dadl-devtools/src/plugin_scaffold.rs` (new)
- `crates/dadl-cli/src/main.rs`, `crates/dadl-cli/tests/devtools_cli.rs`
- `docs/plugin-authoring.md` (new), `docs/plugins.md`, `docs/devtools.md`,
  `docs/roadmap.md`, `README.md`

## Documentation impact

- `docs/plugin-authoring.md`: full plugin author guide and scaffold walkthrough.
- `docs/plugins.md`: link authoring guide, P-08/scaffolding status.
- `docs/devtools.md`: `dadl plugin init`/`build` command docs.
- `docs/roadmap.md`: P-08 done; recommended next step/backlog.
- `README.md`: link authoring guide and scaffold quickstart.

## Decisions and alternatives

- Reuse `wat` in devtools for scaffold compilation and rebuild; no external wat2wasm
  requirement.
- Fixed WAT responses make scaffold deterministic and immediately valid while
  demonstrating both hooks; guide explains replacing with real logic.
- Single `plugin init` directory with all files; refuse partial overwrite.

## Compatibility, risks, rollback

- Additive CLI subcommands; no changes to standard models.
- Risk: generated manifest integrity mismatch if WAT compile/format changes -> computed
  at generation/build and tested.
- Rollback: remove devtools module/CLI commands/tests/docs.

## Verification

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `DADL_TEST_DATABASE_URL=... cargo test --workspace`
- `pnpm --dir apps/website test` and build
- OpenSpec/SDD checks after verify.md
