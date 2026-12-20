# Plan

## Approach

1. Add providers to kernel capabilities + manifest builder; add ApplicationModel
   plugins/plugin_lock fields and update analyzer/model literals.
2. Add four standard runtime/storage/web manifests + registry/preset registration.
3. Add StoragePort provider_ids overrides and runtime capability gating.
4. Update tests/docs.

## Affected files

- `crates/dadl-kernel/src/lib.rs`
- `crates/dadl-model/src/lib.rs` and all ApplicationModel literals/tests
- `crates/dadl-standard-plugins/src/lib.rs`, `crates/dadl-cli/src/main.rs` (providers display)
- `crates/dadl-analyzer/src/lib.rs`
- `crates/dadl-data/src/{port,memory}.rs`, `crates/dadl-data-postgres/src/storage.rs`
- `crates/dadl-runtime/src/runtime.rs`, `crates/dadl-runtime/tests/runtime_api.rs`
- docs/plugins.md, docs/roadmap.md

## Documentation impact

- `docs/plugins.md`: full standard plugin table/catalog and runtime gating behavior.
- `docs/roadmap.md`: P-03 complete.

## Decisions and alternatives

- Runtime implementations stay in native crates (static in-repo plugin tier) while
  manifests/capabilities/lock and runtime gating are explicit; physical crate extraction
  is optional future refactor.
- Adding plugins/plugin_lock to ApplicationModel makes plugin changes part of canonical
  runtime migration comparison without altering plugin-free models.

## Compatibility, risks, rollback

- Additive serde fields skip when empty/None; legacy programmatic models unaffected.
- Feature-bearing models built without plugins now fail runtime startup by design.
- Rollback: remove fields/manifests/gating/tests/docs.

## Verification

- cargo fmt/clippy/workspace tests with PostgreSQL env
- pnpm tests/build
- OpenSpec/SDD checks after verify.md
