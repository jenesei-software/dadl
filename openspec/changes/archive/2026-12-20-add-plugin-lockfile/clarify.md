# Clarify

Status: CLOSED

## BLOCKER questions

None.

## Non-blockers

- **Path/schema** -> assumption: default `dadl.lock` next to model file; JSON with
  `lock_version: 1`, `platform_version`, `host_abi_version`, `manifest_schema_version`,
  `lock_hash`, ordered `plugins`; pretty JSON + trailing newline.
- **Lock hash** -> assumption: extend existing kernel lock lines/hash with platform,
  ABI, manifest schema and dependency constraints; lockfile internally recomputes hash
  from entries for tamper detection.
- **CLI flags** -> assumption: `dadl plugins --model <path> [--lockfile <path>]
  [--write-lock] [--check-lock|--frozen]`; `--write-lock` writes, check flags never
  modify; automatic verification uses sibling lockfile only when it exists unless frozen.
- **Runtime scope** -> assumption: runtime verifies sibling lockfile against model
  `plugin_lock`/`plugins` and lock internal validity; no external plugin loading added.
- **Examples/CI** -> assumption: generate lockfiles for `examples/issue-tracker` and
  `examples/website`, commit them, and run `--frozen` checks in CI; legacy models without
  lockfiles still work.

## Gap register

| Unknown | Impact | Assumption / status | Owner |
|---|---|---|---|
| Cross-machine lockfile conflict merge | Concurrent updates | Deterministic sorted plugin order; regenerate via `--write-lock` | maintainers |
| Remote plugin download from lock | Reproducible fetch | Out of scope; external `--plugin-dir` artifacts still required | maintainers |

## Rework history

| Cycle | Trigger | Classification | Return to | Invalidated artifacts | Regression scenario |
|---|---|---|---|---|---|
| None | None | None | None | None | None |
