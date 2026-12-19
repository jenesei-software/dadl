## Goal

Introduce the plugin-first DADL kernel: explicit plugin manifests/selection, capability
resolution, deterministic lock metadata, capability-gated model sections, and
missing-capability diagnostics so a model cannot use application features without
enabling the plugins that provide them.

## Context

DADL currently hardcodes the root sections `entities`, `permissions`, `workflows`, and
`views` in the analyzer. The planned site/landing work requires arbitrary features and
UI primitives (HTML/CSS/JS, docs, wordmark, build/runtime extensions) to be contributed
by plugins, with a bare kernel that cannot run an application by itself. This change
delivers the kernel contract and standard in-repo plugin descriptors; extracting
existing features into separate plugin packages and site plugins are follow-ups.

## In scope / out of scope

### In scope

- New `dadl-kernel` crate: plugin manifests (id/version/DADL compatibility/sections/
  includes/requires/description), registration, resolution with version constraints,
  preset expansion, dependency/lifecycle ordering, duplicate/cycle/unknown/invalid
  diagnostics, and deterministic lock hash metadata.
- `plugins` root section: sequence of plugin id strings or `{id, version?, config?}`
  mappings; optional (bare envelope valid), validated by the kernel.
- Standard kernel descriptors for current built-in sections:
  `@dadl/plugin-data-core` (`entities`), `@dadl/plugin-permissions` (`permissions`),
  `@dadl/plugin-workflows` (`workflows`), `@dadl/plugin-views` (`views`), and
  `@dadl/preset-app` including all four.
- Capability-gated analyzer: root sections are accepted only when an enabled plugin
  provides them; missing capability emits `DADL_MISSING_CAPABILITY` at the section path
  naming provider plugins/preset; unknown root properties keep `DADL_UNKNOWN_PROPERTY`;
  existing validation still runs for diagnostics.
- `dadl plugins [--model <path>] [--format human|json]` CLI listing registry manifests
  or resolving a model's plugin lock hash.
- Update examples/templates/inline test models to declare `@dadl/preset-app` (or
  explicit plugins), update analyzer tests with standard-plugin helper and add strict
  kernel tests, update docs.

### Out of scope

- Extracting existing Rust/TS implementations into separately packaged plugin crates or
  external dynamic/WASM loading (next change `extract-standard-plugins`).
- Site/HTML/docs/wordmark plugin implementations and the declarative landing example.
- Plugin marketplace/registry network fetching, sandbox capability enforcement at
  runtime, hot reload.

## Acceptance criteria

- [ ] Kernel resolves `plugins` declarations (strings/mappings), preset includes,
  dependencies, version requirements, and computes a deterministic lock hash; unknown,
  malformed, duplicate, cyclic, or version-incompatible plugins produce path-scoped
  diagnostics.
- [ ] Bare envelope (`version` + `application`, no feature sections/plugins) is valid;
  feature sections without an enabled provider fail with `DADL_MISSING_CAPABILITY`
  naming required plugin(s); enabling `@dadl/plugin-data-core` alone allows `entities`
  but rejects `permissions` until its plugin is enabled; enabling `@dadl/preset-app`
  preserves current models.
- [ ] `dadl plugins` lists standard plugin manifests and resolves/locks a model; JSON
  and human outputs tested.
- [ ] Examples/templates declare plugins; all Rust/CLI/runtime/PostgreSQL tests,
  fmt/clippy, website docs build/test, and OpenSpec/SDD checks pass; docs updated.

## Capabilities

### New Capabilities

- `dadl-plugin-kernel`: kernel manifests, resolution/locking, capability-gated model
  validation, and plugin CLI metadata.

### Modified Capabilities

- `dadl-language`: root document semantics updated for optional `plugins` and
  plugin-provided feature sections (bare envelope valid; missing capability diagnostic).

## Assumptions

- Kernel ships in-repo standard plugin descriptors now; models explicitly enable plugins
  (including `@dadl/preset-app`) and existing examples/tests are migrated.
- Plugin config is accepted as opaque JSON-compatible data and included in lock
  metadata; no runtime behavior consumes config in this slice.
- Unknown top-level keys remain `DADL_UNKNOWN_PROPERTY`; known sections requiring an
  unenabled registered provider return `DADL_MISSING_CAPABILITY`.
