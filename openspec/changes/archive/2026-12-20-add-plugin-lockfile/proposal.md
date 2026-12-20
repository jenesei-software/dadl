## Goal

Add a persisted, versioned `dadl.lock` plugin lockfile with deterministic contents
covering platform/ABI/dependency metadata, plus CLI write/check/frozen workflows and
automatic lock verification in `dadl check`/`build`/`dev` and runtime model loading.

## Context

Plugin resolution currently computes only an ephemeral `lock_hash` printed by
`dadl plugins` and stored in `ApplicationModel.plugin_lock`; no lockfile is written or
validated. This prevents reproducible plugin sets across machines/CI and contradicts
documentation that mentions lockfiles.

## In scope / out of scope

### In scope

- Kernel `Lockfile`/`LockedPlugin` schema (`lock_version: 1`) with platform version,
  host ABI version, manifest schema version, deterministic `lock_hash`, and ordered
  plugin entries (id, version, source standard/external, dadl/abi requirements,
  includes/requires dependencies, config, permissions, entry, integrity).
- Lock hash expansion to include platform/ABI/manifest schema and dependency
  constraints in addition to id/version/config/permissions/integrity.
- Lockfile parse/validate/compare APIs (`DADL_INVALID_LOCKFILE`/
  `DADL_LOCKFILE_MISMATCH`) and default `<model_dir>/dadl.lock` path helper.
- CLI `dadl plugins --model <path> [--lockfile <path>] [--write-lock] [--check-lock|--frozen]`
  with file IO and JSON/human output; automatic verification when a sibling lockfile
  exists during `check`/`build`/`dev` and runtime `load_model`.
- Lockfiles for repository example models, CI `--frozen` checks, tests and bilingual
  docs updates; mark backlog P-10 done and regenerate roadmap pages.

### Out of scope

- Remote registry/download of plugins or lockfile dependency resolution across
  multiple versions.
- Encrypting/signing the lockfile beyond the existing artifact SHA-256 integrity.

## Acceptance criteria

- [ ] `dadl.lock` JSON has `lock_version: 1`, platform/ABI/manifest-schema versions,
      deterministic `lock_hash`, and complete resolved plugin entries; lock hash changes
      when platform/ABI/dependency constraints/config/permissions/integrity change.
- [ ] `dadl plugins --model ... --write-lock` writes the lockfile (or `--lockfile`
      path); `--check-lock`/`--frozen` validates current lock and fails on missing,
      invalid, or stale/tampered lock with path-scoped diagnostics.
- [ ] `dadl check`, `dadl build`, `dadl dev`, and runtime `load_model` auto-verify a
      sibling `dadl.lock` when present and reject mismatch/invalid lockfiles before
      proceeding; models without lockfiles retain current behavior.
- [ ] Example models have up-to-date `dadl.lock` files, CI verifies frozen locks, and
      tests cover write/check/frozen/tamper/missing/auto-verification.
- [ ] Documentation and backlog status (P-10) updated.

## Capabilities

### New Capabilities

### Modified Capabilities

- `dadl-plugin-kernel`: persisted lockfile schema/validation/deterministic hash, lock
  hash expansion for platform/ABI/dependencies, CLI lockfile write/check/frozen
  options, and automatic check/build/dev/runtime sibling lock verification.

## Assumptions

- Lockfile filename defaults to `dadl.lock` next to the model file; `--lockfile` can
  override it. Lockfile JSON uses deterministic `serde_json::to_string_pretty` output
  with 2-space indentation and trailing newline.
- Lockfile presence is optional for legacy models; if present it must verify. CI adds
  `--frozen` checks for checked-in example locks.
- Runtime verification uses the model's resolved `plugin_lock`/`plugins` and lockfile
  contents/platform/ABI/schema; it does not add remote plugin loading.

## Verification

- Kernel lockfile unit tests (build/render/parse/validate/verify/tamper/platform/ABI/
  dependency hash changes).
- CLI tests for write/check/frozen, custom `--lockfile`, missing/stale/tampered locks,
  and automatic check/build rejection; runtime `load_model` lock verification test.
- Example lockfile regeneration + `--frozen` checks, full cargo fmt/clippy/test
  workspace, website tests/parity, `node scripts/backlog.mjs check`.
