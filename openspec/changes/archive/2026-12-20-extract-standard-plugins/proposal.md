## Goal

Extract the standard DADL plugin definitions and `@dadl/preset-app` out of the kernel
into a dedicated `dadl-standard-plugins` crate so `dadl-kernel` ships no built-in
plugins and kernel/standard packages have clean boundaries.

## Context

`dadl-kernel` currently embeds descriptors for data-core, permissions, workflows, views,
and `@dadl/preset-app`. That keeps standard policy inside the bare kernel. The next
plugin-first step is to move those definitions/registration into a standard plugin
package while analyzer/CLI use it explicitly; feature validator/runtime extraction can
continue incrementally behind the same capability manifests.

## In scope / out of scope

### In scope

- New crate `crates/dadl-standard-plugins` with per-plugin modules (`data_core`,
  `permissions`, `workflows`, `views`, `presets`) exposing manifests,
  `standard_manifests()`, and `standard_registry()`.
- Remove `PluginRegistry::standard()` and standard descriptor data from `dadl-kernel`;
  kernel remains a generic empty-by-default registry/resolver/lock implementation.
- Analyzer and CLI construct the standard registry through `dadl-standard-plugins`;
  `check_document_with_registry`/custom registries stay supported.
- Kernel tests use custom test manifests; standard crate tests cover standard
  descriptors/preset/lock resolution and that empty kernel rejects `@dadl/preset-app`.
- Docs/roadmap updated with extracted package boundary and remaining incremental
  feature implementation extraction.

### Out of scope

- Moving every analyzer/runtime implementation file into plugin crates (can proceed
  incrementally per capability without changing manifests).
- `@dadl/preset-site`, site/HTML/docs/wordmark plugins, external dynamic/WASM loading.

## Acceptance criteria

- [ ] `dadl-kernel` contains no standard plugin ids/descriptors and its registry resolves
  only explicitly registered manifests.
- [ ] `dadl-standard-plugins` provides the existing standard manifests and
  `@dadl/preset-app` with deterministic resolution/lock hash; analyzer/CLI use it and
  existing behavior/tests remain intact.
- [ ] Kernel tests cover generic custom-manifest resolution/locking/cycles/errors;
  standard package tests cover standard registry and empty-kernel rejection.
- [ ] Docs/roadmap updated; fmt/clippy/workspace tests (PostgreSQL), website test/build,
  and SDD/OpenSpec checks pass.

## Capabilities

### New Capabilities

- `dadl-standard-plugins`: standard in-repo plugin package manifests, preset bundle,
  and registry construction separate from the bare kernel.

### Modified Capabilities

- `dadl-plugin-kernel`: remove standard registry/preset ownership from kernel; kernel
  resolves only explicitly registered plugins.

## Assumptions

- Standard feature implementations remain in analyzer/runtime for now; this change
  extracts plugin metadata/preset ownership and package boundary, enabling later
  incremental feature extraction and site plugins.
- Lock hash for `@dadl/preset-app` remains identical (same ordered ids/versions) so
  existing models/CLI output stay stable.
