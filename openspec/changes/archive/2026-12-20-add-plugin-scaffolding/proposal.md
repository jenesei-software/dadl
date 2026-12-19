## Why

P-08 needs plugin-author adoption support: comprehensive authoring documentation,
ready-to-edit templates, and scaffolding so a new contributor can create, build,
validate, lock, and render an external WASM plugin without reverse-engineering the ABI
or manifest integrity rules.

## What Changes

- Add CLI plugin scaffolding:
  - `dadl plugin init <dir> [--id <plugin-id>]` writes a complete external WASM plugin
    scaffold (`manifest.json`, `plugin.wat`, compiled `plugin.wasm`, `model.yaml`,
    `README.md`) with computed SHA-256 integrity and no overwrite of existing files.
  - `dadl plugin build <dir>` compiles `plugin.wat` to `plugin.wasm` and refreshes
    `manifest.json` `integrity`, enabling a WAT edit -> build -> check loop.
- Implement reusable scaffold/WAT build functions in `dadl-devtools`.
- Add comprehensive `docs/plugin-authoring.md` covering manifest fields, permissions,
  integrity, WASM ABI/memory layout/response JSON, host imports/limits, WAT/Rust
  authoring workflow, scaffolding commands, lock/diagnostics, and in-repo Rust plugin
  path; update `docs/plugins.md`, `docs/devtools.md`, `README.md`, `docs/roadmap.md`.
- Add CLI/devtools tests for scaffold generation, external plugin resolution/check,
  component build, integrity rebuild, and error cases.

## Capabilities

- `dadl-devtools` (modified/added): plugin scaffolding (`plugin init`) and WAT rebuild
  (`plugin build`) commands with templates; authoring guide documentation.

## Assumptions

- Scaffold manifest uses plugin id from `--id` (default `@acme/plugin-example`), version
  `0.1.0`, `dadl: ^0.1`, contribution section `example`, component `example_widget`,
  entry `plugin.wasm`, integrity computed from compiled WAT.
- Scaffold WAT returns valid empty validation diagnostics and a static component
  render (`div.example-widget` + style head), so generated model passes check/build.
- `plugin build` expects `<dir>/plugin.wat` and `<dir>/manifest.json`, writes
  `<dir>/plugin.wasm` (or manifest `entry` if safe relative), updates `integrity`, and
  prints human/JSON report? Human output sufficient plus JSON via `--format` maybe not
  required; keep human output consistent with init.
