## MODIFIED Requirements

### Requirement: Plugin manifests and declarations

The kernel SHALL parse an optional root `plugins` sequence of id strings or
`{id, version?, config?}` mappings. Manifests MUST declare id, semver version,
compatible `dadl` requirement, `manifest_version`, compatible `abi` requirement,
optional includes/requires, and provided sections. Standard kernels/plugins and
scaffolds MUST derive version/requirement values from centralized platform/kernel/ABI
constants. Malformed entries, duplicate/unknown ids, invalid or mismatched version
constraints, invalid schema/ABI, or incompatible manifests MUST report path-scoped
`DADL_INVALID_PLUGIN` or `DADL_UNKNOWN_PLUGIN` diagnostics.

#### Scenario: Valid plugin declarations

- **WHEN** a model declares string ids or `{id, version?, config?}` entries matching registered compatible plugins
- **THEN** the kernel resolves those plugins and accepts the declarations

#### Scenario: Unknown or invalid plugin declarations

- **WHEN** a model declares malformed entries, duplicate/unknown ids, invalid version constraints, or an incompatible kernel requirement
- **THEN** validation fails with path-scoped plugin diagnostics at `plugins` or `plugins.<index>...`

#### Scenario: Manifest schema and host ABI validated

- **WHEN** a manifest has an unsupported `manifest_version` or an `abi` requirement not matching the host ABI
- **THEN** registration or external loading fails with `DADL_INVALID_PLUGIN` naming the manifest/schema/ABI incompatibility

### Requirement: Preset, dependency ordering, and lock metadata

The kernel MUST expand preset `includes` and `requires` dependencies transitively,
order plugins deterministically with dependencies before dependents, reject include/
dependency cycles, validate optional semver constraints on each dependency against the
available active manifest version, and compute a deterministic lock hash from resolved
plugin ids, versions, and canonical config values. Conflicting transitive constraints
or invalid dependency requirement strings MUST fail with path-scoped `DADL_INVALID_PLUGIN`
diagnostics. The kernel MUST NOT register standard or implicit plugins; only explicitly
registered manifests are resolvable.

#### Scenario: Preset expands deterministically

- **WHEN** a model enables a registered preset/manifest with includes and dependencies
- **THEN** resolution includes dependencies before dependents deterministically and yields a stable lock hash across repeated/equivalent models

#### Scenario: Unknown dependency or cycle rejected

- **WHEN** registered plugin manifests form an include/dependency cycle or reference a missing plugin
- **THEN** resolution reports a path-scoped `DADL_INVALID_PLUGIN` diagnostic instead of silently omitting plugins

#### Scenario: Versioned dependency constraints resolved

- **WHEN** registered plugins declare versioned `requires`/`includes` constraints and a model resolves them transitively
- **THEN** matching constraints resolve deterministically, while invalid or conflicting constraints fail with `DADL_INVALID_PLUGIN` before model validation

### Requirement: External plugin manifests, permissions, and integrity

The kernel SHALL load external JSON plugin manifests from a directory: metadata with
explicit `manifest_version` and `abi`, optional `permissions` (`filesystem`, `network`,
`environment`), required safe relative `.wasm` `entry`, and required `sha256:<64 hex>`
`integrity`. Loading MUST reject unknown fields, invalid schema/ABI, invalid
permissions/entries/dependency requirements, missing artifacts, and digest mismatches
with `DADL_INVALID_PLUGIN` at external manifest paths, and include canonical
permissions/integrity in lock lines/hash.

#### Scenario: External plugin package loads and resolves

- **WHEN** `--plugin-dir` contains a valid manifest and matching `.wasm` artifact and the model enables its plugin id
- **THEN** `dadl plugins`/`check` resolve the external plugin, list its capabilities/permissions, and lock lines include its integrity digest

#### Scenario: Invalid or tampered external package rejected

- **WHEN** an external manifest has unknown keys, invalid permission entries, unsafe/missing entry, malformed integrity, or a digest mismatch
- **THEN** loading fails with `DADL_INVALID_PLUGIN` diagnostics at the offending external manifest path and commands exit non-zero

#### Scenario: External manifest contract fields validated

- **WHEN** an external manifest omits `manifest_version`/`abi`, or declares an unsupported schema or incompatible ABI
- **THEN** loading fails with `DADL_INVALID_PLUGIN` at the corresponding external manifest field path
