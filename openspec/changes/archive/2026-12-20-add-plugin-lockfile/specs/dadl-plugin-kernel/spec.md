## MODIFIED Requirements

### Requirement: Preset, dependency ordering, and lock metadata

The kernel MUST expand `includes`/`requires` transitively, order dependencies before
dependents, reject cycles, validate optional semver dependency constraints against the
active manifest version, and compute a deterministic lock hash including platform/ABI/
manifest-schema versions, dependency constraints, resolved plugin ids/versions, canonical
config, permissions, and integrity. Conflicting or invalid constraints MUST fail with
path-scoped `DADL_INVALID_PLUGIN` diagnostics. The kernel MUST NOT register
standard/implicit plugins; only explicitly registered manifests resolve.

#### Scenario: Preset expands deterministically

- **WHEN** a model enables a registered preset/manifest with includes and dependencies
- **THEN** resolution includes dependencies before dependents deterministically and yields a stable lock hash across repeated/equivalent models

#### Scenario: Unknown dependency or cycle rejected

- **WHEN** registered plugin manifests form an include/dependency cycle or reference a missing plugin
- **THEN** resolution reports a path-scoped `DADL_INVALID_PLUGIN` diagnostic instead of silently omitting plugins

#### Scenario: Versioned dependency constraints resolved

- **WHEN** registered plugins declare versioned `requires`/`includes` constraints and a model resolves them transitively
- **THEN** matching constraints resolve deterministically, while invalid or conflicting constraints fail with `DADL_INVALID_PLUGIN` before model validation

#### Scenario: Lock hash covers platform and dependency graph

- **WHEN** resolved plugins are hashed with changed platform/ABI/manifest schema or dependency constraints
- **THEN** the deterministic lock hash and lock lines change accordingly, while equivalent resolutions stay stable

### Requirement: External plugin manifests, permissions, and integrity

The kernel SHALL load external JSON manifests with explicit `manifest_version`/`abi`,
optional `permissions`, required safe relative `.wasm` `entry`, and required
`sha256:<64 hex>` `integrity`. Loading MUST reject unknown fields, invalid schema/ABI,
permissions/entries/dependency requirements, missing artifacts, or digest mismatches
with `DADL_INVALID_PLUGIN` at external paths, and include permissions/integrity in lock
lines/hash.

#### Scenario: External plugin package loads and resolves

- **WHEN** `--plugin-dir` contains a valid manifest and matching `.wasm` artifact and the model enables its plugin id
- **THEN** `dadl plugins`/`check` resolve the external plugin, list its capabilities/permissions, and lock lines include its integrity digest

#### Scenario: Invalid or tampered external package rejected

- **WHEN** an external manifest has unknown keys, invalid permission entries, unsafe/missing entry, malformed integrity, or a digest mismatch
- **THEN** loading fails with `DADL_INVALID_PLUGIN` diagnostics at the offending external manifest path and commands exit non-zero

#### Scenario: External manifest contract fields validated

- **WHEN** an external manifest omits `manifest_version`/`abi`, or declares an unsupported schema or incompatible ABI
- **THEN** loading fails with `DADL_INVALID_PLUGIN` at the corresponding external manifest field path

### Requirement: Plugin metadata CLI

The CLI SHALL provide `dadl plugins [--model <path>] [--format human|json]` and a global
repeatable `--plugin-dir <dir>` adding external manifests/artifacts to the registry for
plugin-aware commands. Without a model it MUST list manifests (including
permissions/integrity); with a model it MUST resolve/print plugins and lock hash,
failing non-zero with diagnostics on errors. With a model it MUST also support
`--lockfile <path>`, `--write-lock`, and `--check-lock`/`--frozen`: write creates/updates
the deterministic lockfile (default `dadl.lock` beside the model), check/frozen requires
an existing valid lockfile matching resolution, and automatic verification applies to
existing sibling lockfiles for `check`/`build`/`dev` and runtime model loading.

#### Scenario: List plugins and resolve model lock

- **WHEN** a user runs `dadl plugins` and `dadl plugins --model examples/issue-tracker/dadl.yaml` in human or JSON format
- **THEN** the registry listing or resolved lock metadata is emitted with the expected deterministic hash and non-zero failure on unknown plugin declarations

#### Scenario: External plugin directory is listed and validated

- **WHEN** `dadl plugins --plugin-dir <dir>` runs against a directory of external manifests
- **THEN** valid external plugins appear alongside standard plugins and invalid packages fail diagnostics before command work

#### Scenario: Lockfile write, check, and frozen verification

- **WHEN** `dadl plugins --model <path> --write-lock` writes a lockfile and later `--check-lock`/`--frozen` runs (optionally with `--lockfile`)
- **THEN** the written lockfile contains schema/platform/ABI/plugin entries, check succeeds, and missing/invalid/stale/tampered lockfiles fail non-zero with path-scoped diagnostics without modifying files

#### Scenario: Check, build, dev, and runtime enforce sibling lockfiles

- **WHEN** `dadl check`/`build`/`dev` or runtime `load_model` runs on a model with an existing sibling `dadl.lock` that is valid or stale/tampered
- **THEN** the valid lock proceeds normally while stale/tampered lockfiles are rejected with diagnostics before schema/runtime work; models without lockfiles keep prior behavior

## ADDED Requirements

### Requirement: Persisted plugin lockfile schema and verification

The kernel SHALL provide a versioned `Lockfile` JSON schema (`lock_version: 1`) with
platform/ABI/schema versions, deterministic `lock_hash`, and ordered `LockedPlugin`
entries. Parse/validation MUST reject malformed JSON, unsupported versions, duplicate
IDs, and hash mismatches with `DADL_INVALID_LOCKFILE`; comparison with resolved
plugins/model MUST report stale/tampered locks with `DADL_LOCKFILE_MISMATCH`.
Runtime/model loading MUST verify sibling lockfiles.

#### Scenario: Lockfile built from resolved plugins validates

- **WHEN** a lockfile is built from resolved plugins and rendered/parsed
- **THEN** rendering is deterministic, schema/platform/ABI/entries match resolution, and validation/verification succeeds

#### Scenario: Invalid or tampered lockfile rejected

- **WHEN** lock JSON is malformed, has unsupported versions, duplicate plugin IDs, an internal hash mismatch, or differs from resolved plugins/model plugins
- **THEN** lockfile parse/validation/verification returns path-scoped `DADL_INVALID_LOCKFILE` or `DADL_LOCKFILE_MISMATCH` diagnostics
