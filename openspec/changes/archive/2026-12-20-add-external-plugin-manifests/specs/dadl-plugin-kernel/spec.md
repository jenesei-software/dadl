## ADDED Requirements

### Requirement: External plugin manifests, permissions, and integrity

The kernel SHALL load external JSON plugin manifests from a directory: metadata plus
optional `permissions` (`filesystem`, `network`, `environment`), required safe relative
`.wasm` `entry`, and required `sha256:<64 hex>` `integrity`. Loading MUST reject unknown
fields, invalid permissions/entries, missing artifacts, and digest mismatches with
`DADL_INVALID_PLUGIN` at external manifest paths, and include canonical
permissions/integrity in lock lines/hash.

#### Scenario: External plugin package loads and resolves

- **WHEN** `--plugin-dir` contains a valid manifest and matching `.wasm` artifact and the model enables its plugin id
- **THEN** `dadl plugins`/`check` resolve the external plugin, list its capabilities/permissions, and lock lines include its integrity digest

#### Scenario: Invalid or tampered external package rejected

- **WHEN** an external manifest has unknown keys, invalid permission entries, unsafe/missing entry, malformed integrity, or a digest mismatch
- **THEN** loading fails with `DADL_INVALID_PLUGIN` diagnostics at the offending external manifest path and commands exit non-zero

## MODIFIED Requirements

### Requirement: Plugin metadata CLI

The CLI SHALL provide `dadl plugins [--model <path>] [--format human|json]` and accept a
global repeatable `--plugin-dir <dir>` so external manifests/artifacts join the standard
registry for plugin-aware commands (`check`, `build`, `plugins`, `inspect`, `graph`,
`eval`, `dev`). Without a model it MUST list registered manifests (including external
permissions/integrity); with a model it MUST resolve and print plugin ids/versions and
lock hash, failing non-zero with diagnostics on resolution/loading errors.

#### Scenario: List plugins and resolve model lock

- **WHEN** a user runs `dadl plugins` and `dadl plugins --model examples/issue-tracker/dadl.yaml` in human or JSON format
- **THEN** the registry listing or resolved lock metadata is emitted with the expected deterministic hash and non-zero failure on unknown plugin declarations

#### Scenario: External plugin directory is listed and validated

- **WHEN** `dadl plugins --plugin-dir <dir>` runs against a directory of external manifests
- **THEN** valid external plugins appear alongside standard plugins and invalid packages fail diagnostics before command work
