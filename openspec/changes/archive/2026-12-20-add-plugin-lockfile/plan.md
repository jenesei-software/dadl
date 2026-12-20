# Plan

## Approach

Add `crates/dadl-kernel/src/lockfile.rs` defining `Lockfile`/`LockedPlugin` schema and
helpers (`from_resolved`, `render_json`, `parse`, `validate`, `verify_resolved`,
`verify_model`, default lockfile path), using platform/ABI/schema constants and lock
hash computation. Extend `ResolvedPlugin` with `dadl`/`abi`/`manifest_version`/`entry`
and expand kernel lock lines/hash (`finalize_resolution`) to include platform/ABI/schema
and dependency constraints. Add CLI `plugins` flags for writing/checking/frozen locks
and automatic sibling lock verification for `check`/`build`/`dev`; add runtime
`load_model` sibling lock verification. Generate checked-in example lockfiles, add CI
frozen checks, tests and bilingual docs; update backlog P-10 and regenerate roadmap.

## Affected files and modules

- `crates/dadl-kernel/src/{lib.rs,lockfile.rs}`: lockfile types/validation/verification,
  default path helper, expanded lock lines/hash, resolved metadata fields, tests.
- `crates/dadl-cli/src/main.rs`, `crates/dadl-cli/tests/plugins_cli.rs` and related CLI
  tests: `plugins` `--lockfile`/`--write-lock`/`--check-lock`/`--frozen`, sibling lock
  helpers in check/build/dev, tests.
- `crates/dadl-runtime/src/runtime.rs` (and tests): `load_model` sibling lock
  verification.
- `examples/issue-tracker/dadl.lock`, `examples/website/dadl.lock`: generated locks.
- `.github/workflows/ci.yml`: frozen lock checks for examples.
- `README.md`, `docs/{en-US,ru-RU}/{plugins,plugin-authoring,devtools}.md`, docs README
  mirrors, `docs/backlog.json` P-10 done + regenerated roadmap pages.

## Documentation impact

- Update `docs/en-US/plugins.md` / `docs/ru-RU/plugins.md`: lockfile schema/default path,
  expanded lock hash/platform/ABI/dependency coverage, frozen/auto verification.
- Update `docs/en-US/plugin-authoring.md` / `docs/ru-RU/plugin-authoring.md`: lockfile
  generation, lock lines, integrity/config/permission changes affecting lock.
- Update `docs/en-US/devtools.md` / `docs/ru-RU/devtools.md` + README mirrors:
  `dadl plugins` lock flags and CI `--frozen` checks.
- Update `docs/backlog.json` P-10 status/notes/snapshot and regenerate roadmap pages.

## Decisions and alternatives

- Lockfile lives in kernel so CLI, runtime, and embedders share exact schema/verify
  logic; lockfile entries are ordered by resolution order (dependencies before
  dependents) with deterministic JSON.
- Verify internal lock hash from locked entries in addition to matching resolved
  plugins/model lock to catch manual tampering.
- Keep lockfile optional for legacy models but enforce whenever present; `--frozen`
  additionally requires existence for CI.

## Compatibility, risks, and rollback

- Existing lock_hash values change due expanded hash inputs; no prior lockfiles exist,
  and tests only assert deterministic sha256 format/equality. Existing models without
  lockfiles keep behavior; adding example lockfiles makes CI catch drift. Rollback
  limited to lockfile module/CLI/runtime hooks/example lockfiles/docs.
- Runtime verification uses model plugin lock/ids + lock internal consistency; it does
  not replace plugin loading/registry checks.

## Open assumptions

- See `clarify.md`: default sibling `dadl.lock`, JSON schema v1, CLI flags/aliases,
  runtime verification scope, checked-in example locks.

## Verification

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` with PostgreSQL.
- CLI tests write/check/frozen/tamper/missing/custom path and check/build automatic
  rejection; runtime load_model lock test; example `--frozen` checks.
- `node scripts/backlog.mjs check`, website tests/parity after docs update, OpenSpec
  strict validate/archive, `sdd-state check`, `check-change-size`.
