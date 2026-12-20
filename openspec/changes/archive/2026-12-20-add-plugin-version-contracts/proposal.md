## Goal

Make plugin/platform versioning explicit and dependency-aware: centralize platform,
kernel, manifest-schema and host-ABI versions, validate manifest/ABI compatibility,
and support semver constraints on `requires`/`includes` dependencies with transitive
conflict diagnostics.

## Context

Plugins currently declare `version` and `dadl` (kernel semver range), and models can
constrain direct plugin versions, but `requires`/`includes` are id-only, standard
plugin versions and kernel version are duplicated literals (`0.1.0`/`^0.1`), and the
WASM manifest/host ABI has no explicit version contract.

## In scope / out of scope

### In scope

- Kernel source constants: platform/kernel version derived from crate version,
  manifest schema version (`1`), host ABI version (`1.0.0`), and derived caret
  requirement helpers for platform and ABI.
- `PluginManifest` fields `manifest_version` and `abi`; registry/external validation of
  schema version and ABI semver compatibility; standard/scaffold manifests sourced from
  platform constants.
- Versioned plugin dependency format (`PluginDependency { id, version? }`) with
  backward-compatible string ids, validation of dependency version requirements, and
  transitive resolution/conflict checking in `resolve_one` (single active manifest per
  id still, conflicts rejected clearly).
- Tests for centralized versions, manifest/ABI rejection, dependency constraint
  conflicts, and scaffold manifest values; docs updates in both locales.

### Out of scope

- Persistent lockfiles, frozen/lock CLI commands, runtime lock verification (next
  `add-plugin-lockfile` change).
- Multiple simultaneously registered versions of one plugin id or package registry.
- Switching standard plugin versions away from the platform release train.

## Acceptance criteria

- [ ] Platform/kernel/manifest-schema/ABI constants are single-sourced; standard
  plugins and scaffold use platform version and platform/ABI requirement helpers.
- [ ] Manifests declare and validate `manifest_version` and `abi`; invalid schema or
  ABI-incompatible manifests fail registration/external load with diagnostics.
- [ ] `includes`/`requires` support optional semver constraints (`{id, version}` or
  legacy string id); invalid constraints fail and transitive conflicts produce
  path-scoped `DADL_INVALID_PLUGIN` diagnostics.
- [ ] Plugin metadata/scaffold lock/resolution behavior remains deterministic and
  existing models continue resolving.
- [ ] Documentation and backlog status (P-09) updated.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dadl-plugin-kernel`: centralized version/ABI constants, manifest schema/ABI
  validation, versioned dependency constraints and conflict resolution.
- `dadl-devtools`: scaffold manifest emits centralized platform version, `dadl`
  requirement, manifest schema and ABI fields.

## Assumptions

- Platform version is the kernel crate/workspace version (`env!("CARGO_PKG_VERSION")`);
  `KERNEL_VERSION` aliases it for compatibility. Host ABI version is `1.0.0` with
  requirement `^1.0`; manifest schema version is `1`.
- External manifests must include explicit `manifest_version` and `abi`; string
  `includes`/`requires` remain backward-compatible as unconstrained dependencies,
  while object entries require `id` and optional semver `version`.
- Single active manifest per plugin id is preserved; dependency version constraints are
  checked against that version and conflicting constraints fail instead of multi-version
  selection.
