# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Version source** -> assumption: `PLATFORM_VERSION`/`KERNEL_VERSION` use the kernel
  crate/workspace semver via `env!("CARGO_PKG_VERSION")`; helpers derive `^major.minor`
  (0.x) / `^major` (>=1) requirements instead of duplicating literals.
- **ABI version** -> assumption: `HOST_ABI_VERSION = "1.0.0"` and
  `MANIFEST_SCHEMA_VERSION = 1`; manifests have `manifest_version`/`abi` fields;
  external manifests must include them explicitly.
- **Dependency representation** -> assumption: `PluginDependency { id, version? }`
  serializes as a string id when unconstrained and `{id, version}` when constrained;
  string ids remain accepted for backward compatibility.
- **Resolution model** -> assumption: one active manifest per plugin id remains;
  versioned constraints validate/intersect against it and conflicting constraints fail
  with `DADL_INVALID_PLUGIN` instead of selecting multiple versions.
- **Lockfile** -> assumption: lockfile persistence/frozen checks/runtime verification are
  deferred to the follow-up `add-plugin-lockfile` change; current lock hash behavior is
  preserved in this change unless tests require deterministic dependency metadata.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Multi-version registry/marketplace | Selecting different plugin versions simultaneously | Out of scope; single active version with explicit conflict diagnostics | maintainers |
| Lockfile hash expansion | Including graph/platform/ABI in lock | Deferred to `add-plugin-lockfile` | maintainers |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
