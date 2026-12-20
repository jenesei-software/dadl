# Plan

## Approach

Centralize version constants in `dadl-kernel` (`PLATFORM_VERSION`/`KERNEL_VERSION` from
`env!("CARGO_PKG_VERSION")`, `MANIFEST_SCHEMA_VERSION = 1`, `HOST_ABI_VERSION =
"1.0.0"`, caret requirement helpers). Extend `PluginManifest` with
`manifest_version`/`abi` and introduce `PluginDependency { id, version? }` with custom
serde serialization/deserialization supporting legacy string ids and `{id, version}`
objects. Add builder helpers for platform version/dadl requirement and versioned
platform dependencies; use them across standard plugin manifests and scaffold.
Validate schema/ABI/dependency requirements at registration and external manifest load;
pass dependency version requirements through `resolve_one` so existing-resolved version
conflicts fail with `DADL_INVALID_PLUGIN`. Update CLI plugin printing/tests and docs in
both languages.

## Affected files and modules

- `crates/dadl-kernel/src/lib.rs`: constants/helpers, `PluginManifest` fields/builders,
  `PluginDependency`, registration validation, dependency resolution constraints, tests.
- `crates/dadl-kernel/src/external.rs`: allowed keys/required contract fields,
  `PluginDependency` validation, schema/ABI checks, fixture updates/tests.
- `crates/dadl-standard-plugins/src/lib.rs`, `crates/dadl-plugin-site/src/lib.rs`,
  `crates/dadl-plugin-docs/src/lib.rs`, `crates/dadl-plugin-wordmark/src/lib.rs`:
  standard manifests use centralized platform/version/requirement helpers and versioned
  platform dependencies; tests updated for dependency representation.
- `crates/dadl-devtools/src/plugin_scaffold.rs`: scaffold manifest emits
  platform version/dadl/manifest_version/abi; tests assert values.
- `crates/dadl-cli/src/main.rs`, plugin CLI tests and WASM external test fixtures:
  print versioned dependencies, include manifest_version/abi in external fixtures.
- `docs/en-US/{plugins,plugin-authoring}.md`, `docs/ru-RU/{plugins,plugin-authoring}.md`,
  `docs/backlog.json` (mark P-09 done and regenerate roadmap pages after verification).

## Documentation impact

- Update `docs/en-US/plugins.md` and `docs/ru-RU/plugins.md` for centralized platform
  constants, manifest schema/ABI fields, versioned `requires`/`includes` dependency
  syntax and conflict diagnostics.
- Update `docs/en-US/plugin-authoring.md` and `docs/ru-RU/plugin-authoring.md` manifest
  example/fields for `manifest_version`, `abi`, dependency objects, and scaffold
  version derivation.
- Update `README.md`/locale READMEs only if needed for plugin version model summary.
- Update `docs/backlog.json` P-09 status to done and run
  `node scripts/backlog.mjs render`.

## Decisions and alternatives

- Use single active version per id plus constraint validation instead of multi-version
  registry; satisfies dependency compatibility checks without destabilizing dispatch and
  hooks.
- Use custom `PluginDependency` serde to keep legacy string ids and compact JSON output
  while supporting `{id, version}` constraints.
- Keep `PluginManifest::new` explicit for tests/custom plugins; add `standard` and
  platform dependency helpers so standard/scaffold code has no literal version drift.

## Compatibility, risks, and rollback

- Existing model declarations and string dependency manifests remain valid; external
  manifests now require explicit `manifest_version`/`abi` contract fields (scaffold and
  repository fixtures updated). Rollback limited to kernel/manifest/scaffold/CLI/docs.
- Changing `PluginManifest` field types affects Rust tests/callers in repo; update all
  usages and keep JSON string representation when unconstrained.

## Open assumptions

- See `clarify.md`: platform version from kernel crate, host ABI 1.0.0/schema 1,
  explicit external contract fields, single active version resolution.

## Verification

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` with PostgreSQL.
- Kernel/standard/external/scaffold/CLI tests verify constants, schema/ABI rejection,
  versioned dependency resolution conflicts, scaffold manifest values.
- `node scripts/backlog.mjs check`, website tests/parity (if roadmap regenerated),
  OpenSpec strict validate/archive, `sdd-state check`, `check-change-size`.
